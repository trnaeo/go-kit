use iced::alignment::{Horizontal, Vertical};
use iced::mouse::{self, Button, Cursor};
use iced::widget::canvas::{self, Action, Frame, Geometry, Path, Program, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Theme};

use crate::events::ChartEvent;
use crate::geom::ChartGeometry;
use crate::theme::ChartTheme;
use crate::types::{ChartData, ChartMode, MistakeSeverity};

/// Caching container for static layers of the chart widget.
#[derive(Debug, Default)]
pub struct ChartCache {
    pub grid_cache: canvas::Cache,
    pub curve_cache: canvas::Cache,
}

impl ChartCache {
    /// Creates a new empty chart cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears both grid and curve caches, forcing a redraw.
    pub fn clear(&self) {
        self.grid_cache.clear();
        self.curve_cache.clear();
    }
}

/// Internal state tracked across frames by the canvas widget.
#[derive(Debug, Clone, Default)]
pub struct ChartProgramState {
    pub hovered_move: Option<usize>,
}

/// Core Canvas Program for the evaluation chart widget.
pub struct ChartProgram<'a, Message> {
    pub data: &'a ChartData,
    pub current_move: Option<usize>,
    pub mode: ChartMode,
    pub theme: ChartTheme,
    pub show_labels: bool,
    pub inaccuracy_threshold: f32,
    pub mistake_threshold: f32,
    pub blunder_threshold: f32,
    pub cache: Option<&'a ChartCache>,
    pub on_event: Option<Box<dyn Fn(ChartEvent) -> Message + 'a>>,
}

impl<'a, Message> ChartProgram<'a, Message> {
    /// Creates a new chart program instance.
    pub fn new(data: &'a ChartData) -> Self {
        Self {
            data,
            current_move: None,
            mode: ChartMode::Winrate,
            theme: ChartTheme::default(),
            show_labels: true,
            inaccuracy_threshold: 0.05,
            mistake_threshold: 0.10,
            blunder_threshold: 0.20,
            cache: None,
            on_event: None,
        }
    }

    // --- DRAWING LAYERS ---

    /// Layer 1: Draws background, grid lines, central baseline, and axis labels.
    pub fn render_grid(&self, geom: &ChartGeometry, frame: &mut Frame) {
        // 1. Overall and plot background
        if self.theme.background != Color::TRANSPARENT {
            let bg_path = Path::rectangle(geom.bounds.position(), geom.bounds.size());
            frame.fill(&bg_path, self.theme.background);
        }

        if self.theme.plot_background != Color::TRANSPARENT {
            let plot_path = Path::rectangle(geom.plot_rect.position(), geom.plot_rect.size());
            frame.fill(&plot_path, self.theme.plot_background);
        }

        // 2. Horizontal grid lines & Y-axis labels
        let y_ticks = geom.y_ticks();
        for (label, y, is_baseline) in y_ticks {
            let start = Point::new(geom.plot_rect.x, y);
            let end = Point::new(geom.plot_rect.x + geom.plot_rect.width, y);
            let line = Path::line(start, end);

            if is_baseline {
                frame.stroke(
                    &line,
                    Stroke::default()
                        .with_color(self.theme.center_line_color)
                        .with_width(self.theme.center_line_width),
                );
            } else {
                frame.stroke(
                    &line,
                    Stroke::default()
                        .with_color(self.theme.grid_line_color)
                        .with_width(self.theme.grid_line_width),
                );
            }

            if self.show_labels {
                let text_pos = Point::new(geom.plot_rect.x - 6.0, y);
                frame.fill_text(Text {
                    content: label,
                    position: text_pos,
                    color: self.theme.label_color,
                    size: self.theme.font_size.into(),
                    align_x: Horizontal::Right.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });
            }
        }

        // 3. Vertical grid lines & X-axis labels
        let x_ticks = geom.x_ticks();
        for (step, x) in x_ticks {
            let start = Point::new(x, geom.plot_rect.y);
            let end = Point::new(x, geom.plot_rect.y + geom.plot_rect.height);
            let line = Path::line(start, end);

            frame.stroke(
                &line,
                Stroke::default()
                    .with_color(self.theme.grid_line_color)
                    .with_width(self.theme.grid_line_width),
            );

            // Tick mark at the bottom of the plot
            let tick_bottom = Point::new(x, geom.plot_rect.y + geom.plot_rect.height + 3.0);
            let tick_path = Path::line(end, tick_bottom);
            frame.stroke(
                &tick_path,
                Stroke::default()
                    .with_color(self.theme.grid_line_color)
                    .with_width(1.0),
            );

            if self.show_labels {
                let text_pos = Point::new(x, geom.plot_rect.y + geom.plot_rect.height + 6.0);
                frame.fill_text(Text {
                    content: step.to_string(),
                    position: text_pos,
                    color: self.theme.label_color,
                    size: self.theme.font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Top,
                    ..Default::default()
                });
            }
        }
    }

    /// Layer 2: Draws Black/White area fills and the main evaluation curve.
    pub fn render_curve(&self, geom: &ChartGeometry, frame: &mut Frame) {
        if self.data.points.is_empty() {
            return;
        }

        let baseline_y = geom.baseline_pixel_y();
        let curve_color = match self.mode {
            ChartMode::Winrate => self.theme.winrate_curve_color,
            ChartMode::ScoreLead => self.theme.score_curve_color,
        };

        // 1. Draw shaded area fills above & below baseline
        for i in 0..self.data.points.len() - 1 {
            let p1 = &self.data.points[i];
            let p2 = &self.data.points[i + 1];

            let pt1 = geom.point_to_pixel(p1);
            let pt2 = geom.point_to_pixel(p2);

            let (y1, y2) = (pt1.y, pt2.y);
            let (x1, x2) = (pt1.x, pt2.x);

            let p1_above = y1 <= baseline_y;
            let p2_above = y2 <= baseline_y;

            if p1_above && p2_above {
                // Entire segment is above baseline (Black's advantage)
                let area_path = Path::new(|builder| {
                    builder.move_to(Point::new(x1, baseline_y));
                    builder.line_to(Point::new(x1, y1));
                    builder.line_to(Point::new(x2, y2));
                    builder.line_to(Point::new(x2, baseline_y));
                    builder.close();
                });
                frame.fill(&area_path, self.theme.black_advantage_fill);
            } else if !p1_above && !p2_above {
                // Entire segment is below baseline (White's advantage)
                let area_path = Path::new(|builder| {
                    builder.move_to(Point::new(x1, baseline_y));
                    builder.line_to(Point::new(x1, y1));
                    builder.line_to(Point::new(x2, y2));
                    builder.line_to(Point::new(x2, baseline_y));
                    builder.close();
                });
                frame.fill(&area_path, self.theme.white_advantage_fill);
            } else {
                // Segment crosses the baseline: split into two sub-trapezoids
                let t = (baseline_y - y1) / (y2 - y1);
                let mid_x = x1 + t * (x2 - x1);

                if p1_above {
                    // First part Black, second part White
                    let black_path = Path::new(|builder| {
                        builder.move_to(Point::new(x1, baseline_y));
                        builder.line_to(Point::new(x1, y1));
                        builder.line_to(Point::new(mid_x, baseline_y));
                        builder.close();
                    });
                    frame.fill(&black_path, self.theme.black_advantage_fill);

                    let white_path = Path::new(|builder| {
                        builder.move_to(Point::new(mid_x, baseline_y));
                        builder.line_to(Point::new(x2, y2));
                        builder.line_to(Point::new(x2, baseline_y));
                        builder.close();
                    });
                    frame.fill(&white_path, self.theme.white_advantage_fill);
                } else {
                    // First part White, second part Black
                    let white_path = Path::new(|builder| {
                        builder.move_to(Point::new(x1, baseline_y));
                        builder.line_to(Point::new(x1, y1));
                        builder.line_to(Point::new(mid_x, baseline_y));
                        builder.close();
                    });
                    frame.fill(&white_path, self.theme.white_advantage_fill);

                    let black_path = Path::new(|builder| {
                        builder.move_to(Point::new(mid_x, baseline_y));
                        builder.line_to(Point::new(x2, y2));
                        builder.line_to(Point::new(x2, baseline_y));
                        builder.close();
                    });
                    frame.fill(&black_path, self.theme.black_advantage_fill);
                }
            }
        }

        // 2. Main Evaluation Line Curve
        let curve_path = Path::new(|builder| {
            if let Some(first) = self.data.points.first() {
                builder.move_to(geom.point_to_pixel(first));
                for point in self.data.points.iter().skip(1) {
                    builder.line_to(geom.point_to_pixel(point));
                }
            }
        });

        frame.stroke(
            &curve_path,
            Stroke::default()
                .with_color(curve_color)
                .with_width(self.theme.curve_width),
        );
    }

    /// Layer 3 & 4: Draws Mistake/Blunder indicators, Playhead line, and Hover cursor.
    pub fn render_dynamic(
        &self,
        geom: &ChartGeometry,
        frame: &mut Frame,
        state: &ChartProgramState,
    ) {
        // --- 1. Mistake & Blunder Markers ---
        let mistakes = self.data.detect_mistakes(
            self.inaccuracy_threshold,
            self.mistake_threshold,
            self.blunder_threshold,
        );

        for mistake in mistakes {
            if let Some(point) = self.data.find_by_move(mistake.move_number) {
                let pixel = geom.point_to_pixel(point);
                let color = self.theme.mistake_color(mistake.severity);
                let radius = match mistake.severity {
                    MistakeSeverity::Blunder => self.theme.blunder_marker_radius + 0.5,
                    MistakeSeverity::Mistake => self.theme.blunder_marker_radius,
                    MistakeSeverity::Inaccuracy => self.theme.blunder_marker_radius - 0.5,
                };

                // Outer high-contrast ring
                let outer_circle = Path::circle(pixel, radius + 1.2);
                frame.fill(&outer_circle, Color::from_rgba(1.0, 1.0, 1.0, 0.85));

                // Colored core
                let inner_circle = Path::circle(pixel, radius);
                frame.fill(&inner_circle, color);
            }
        }

        // --- 2. Playhead (Current Move Marker) ---
        if let Some(current_step) = self.current_move {
            let x = geom.step_to_pixel_x(current_step);
            let top_pos = Point::new(x, geom.plot_rect.y);
            let bottom_pos = Point::new(x, geom.plot_rect.y + geom.plot_rect.height);

            let line_path = Path::line(top_pos, bottom_pos);
            frame.stroke(
                &line_path,
                Stroke::default()
                    .with_color(self.theme.playhead_color)
                    .with_width(self.theme.playhead_width),
            );

            // Playhead indicator bead positioned directly on the curve (or vertically centered if no point)
            let bead_pos = if let Some(point) = self.data.find_by_move(current_step) {
                geom.point_to_pixel(point)
            } else {
                Point::new(x, geom.plot_rect.y + geom.plot_rect.height * 0.5)
            };
            let head_circle = Path::circle(bead_pos, self.theme.playhead_width * 2.2);
            frame.fill(&head_circle, self.theme.playhead_color);
            let inner_circle = Path::circle(bead_pos, self.theme.playhead_width * 1.0);
            frame.fill(&inner_circle, Color::WHITE);
        }

        // --- 3. Interactive Hover Cursor & Tooltip Indicator ---
        if let Some(hovered_step) = state.hovered_move {
            let x = geom.step_to_pixel_x(hovered_step);
            let top_pos = Point::new(x, geom.plot_rect.y);
            let bottom_pos = Point::new(x, geom.plot_rect.y + geom.plot_rect.height);

            // Translucent vertical guide line
            let guide_path = Path::line(top_pos, bottom_pos);
            frame.stroke(
                &guide_path,
                Stroke::default()
                    .with_color(self.theme.hover_guide_color)
                    .with_width(1.0),
            );

            // If a data point exists for this move, highlight the point on the curve
            if let Some(point) = self.data.find_by_move(hovered_step) {
                let pixel = geom.point_to_pixel(point);

                // Halo ring
                let halo = Path::circle(pixel, 6.5);
                frame.fill(&halo, Color::from_rgba(1.0, 1.0, 1.0, 0.35));

                // Bright dot
                let dot = Path::circle(pixel, 4.0);
                frame.fill(&dot, self.theme.hover_dot_color);

                // Inline badge text
                let badge_text = match self.mode {
                    // Both values are stored from Black's point of view: name the side
                    ChartMode::Winrate => format!(
                        "Move {}: B {:.1}%",
                        hovered_step,
                        point.winrate_percentage()
                    ),
                    ChartMode::ScoreLead => {
                        let leader = if point.score_lead >= 0.0 { "B" } else { "W" };
                        format!(
                            "Move {}: {}+{:.1} pts",
                            hovered_step,
                            leader,
                            point.score_lead.abs()
                        )
                    }
                };

                let badge_x = (pixel.x + 8.0).min(geom.plot_rect.x + geom.plot_rect.width - 70.0);
                let badge_y = (pixel.y - 10.0).max(geom.plot_rect.y + 4.0);

                frame.fill_text(Text {
                    content: badge_text,
                    position: Point::new(badge_x, badge_y),
                    color: self.theme.hover_dot_color,
                    size: (self.theme.font_size * 0.95).into(),
                    align_x: Horizontal::Left.into(),
                    align_y: Vertical::Bottom,
                    ..Default::default()
                });
            }
        }
    }
}

impl<'a, Message> Program<Message, Theme, Renderer> for ChartProgram<'a, Message> {
    type State = ChartProgramState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<Action<Message>> {
        let min_max = self.data.min_max_score();
        let geom = ChartGeometry::new(
            bounds,
            self.data.max_move_number(),
            min_max,
            self.mode,
            self.show_labels,
        );

        let publish_event = |event: ChartEvent| -> Option<Action<Message>> {
            self.on_event.as_ref().map(|cb| Action::publish(cb(event)))
        };

        if let iced::Event::Mouse(mouse_event) = event {
            match mouse_event {
                mouse::Event::CursorMoved { .. } => {
                    let cursor_pos = cursor.position_in(bounds);
                    let step_opt = cursor_pos.and_then(|pos| geom.pixel_x_to_step(pos.x, 15.0));

                    if state.hovered_move != step_opt {
                        state.hovered_move = step_opt;
                        return publish_event(ChartEvent::Hovered(step_opt));
                    }
                }
                mouse::Event::ButtonPressed(Button::Left) => {
                    if let Some(cursor_pos) = cursor.position_in(bounds)
                        && let Some(step) = geom.pixel_x_to_step(cursor_pos.x, 15.0)
                    {
                        return publish_event(ChartEvent::Clicked(step));
                    }
                }
                mouse::Event::CursorLeft if state.hovered_move.is_some() => {
                    state.hovered_move = None;
                    return publish_event(ChartEvent::Hovered(None));
                }
                _ => {}
            }
        }

        None
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let min_max = self.data.min_max_score();
        let geom = ChartGeometry::new(
            bounds,
            self.data.max_move_number(),
            min_max,
            self.mode,
            self.show_labels,
        );

        let grid_geom = if let Some(cache) = self.cache {
            cache.grid_cache.draw(renderer, bounds.size(), |frame| {
                self.render_grid(&geom, frame);
            })
        } else {
            let mut frame = Frame::new(renderer, bounds.size());
            self.render_grid(&geom, &mut frame);
            frame.into_geometry()
        };

        let curve_geom = if let Some(cache) = self.cache {
            cache.curve_cache.draw(renderer, bounds.size(), |frame| {
                self.render_curve(&geom, frame);
            })
        } else {
            let mut frame = Frame::new(renderer, bounds.size());
            self.render_curve(&geom, &mut frame);
            frame.into_geometry()
        };

        let mut dynamic_frame = Frame::new(renderer, bounds.size());
        self.render_dynamic(&geom, &mut dynamic_frame, state);
        let dynamic_geom = dynamic_frame.into_geometry();

        vec![grid_geom, curve_geom, dynamic_geom]
    }
}
