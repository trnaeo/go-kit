use iced::alignment::{Horizontal, Vertical};
use iced::mouse::{self, Cursor};
use iced::widget::canvas::{Action, Frame, Geometry, Path, Program, Stroke, Text};
use iced::{Color, Point as PixelPoint, Rectangle, Renderer, Size, Theme};

use crate::events::{BoardEvent, DragState};
use crate::geom::BoardGeometry;
use crate::markers::{FreehandShape, HeatmapPoint, Marker};
use crate::state::{BoardCache, BoardData};
use crate::theme::{BoardTheme, StoneRenderStyle};
use crate::types::{Modifiers, MouseButton, Point, StoneColor};

/// Internal state maintained by the Iced Canvas program across frames.
#[derive(Debug, Default)]
pub struct ProgramState {
    pub hovered_point: Option<Point>,
    pub active_drag: Option<DragState>,
    pub modifiers: Modifiers,
}

/// The core Go board canvas program implementing `iced::widget::canvas::Program`.
pub struct BoardProgram<'a, Message> {
    pub data: &'a BoardData,
    pub cache: Option<&'a BoardCache>,
    pub theme: BoardTheme,
    pub stone_style: StoneRenderStyle,
    pub on_event: Option<Box<dyn Fn(BoardEvent) -> Message + 'a>>,
}

impl<'a, Message> BoardProgram<'a, Message> {
    pub fn new(data: &'a BoardData) -> Self {
        Self {
            data,
            cache: None,
            theme: BoardTheme::kaya(),
            stone_style: StoneRenderStyle::Realistic3D,
            on_event: None,
        }
    }

    pub fn with_cache(mut self, cache: &'a BoardCache) -> Self {
        self.cache = Some(cache);
        self
    }

    pub fn with_theme(mut self, theme: BoardTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_stone_style(mut self, style: StoneRenderStyle) -> Self {
        self.stone_style = style;
        self
    }

    pub fn on_event(mut self, f: impl Fn(BoardEvent) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(f));
        self
    }

    // --- DRAWING METHODS ---

    /// Layer 1: Draws board wood background, grid lines, star points, and coordinate labels.
    pub fn render_grid(&self, geom: &BoardGeometry, frame: &mut Frame) {
        // 1. Board background
        let bg_path = Path::rectangle(geom.board_rect.position(), geom.board_rect.size());
        frame.fill(&bg_path, self.theme.board_background);

        // Outer border
        frame.stroke(
            &bg_path,
            Stroke::default()
                .with_color(self.theme.grid_line_color)
                .with_width(self.theme.grid_line_width * 1.5),
        );

        let grid_size = geom.board_size;

        // 2. Grid lines
        for i in 0..grid_size {
            // Horizontal line
            let h_start = geom.point_to_pixel(Point::new(0, i));
            let h_end = geom.point_to_pixel(Point::new(grid_size - 1, i));
            let h_line = Path::line(h_start, h_end);
            frame.stroke(
                &h_line,
                Stroke::default()
                    .with_color(self.theme.grid_line_color)
                    .with_width(self.theme.grid_line_width),
            );

            // Vertical line
            let v_start = geom.point_to_pixel(Point::new(i, 0));
            let v_end = geom.point_to_pixel(Point::new(i, grid_size - 1));
            let v_line = Path::line(v_start, v_end);
            frame.stroke(
                &v_line,
                Stroke::default()
                    .with_color(self.theme.grid_line_color)
                    .with_width(self.theme.grid_line_width),
            );
        }

        // 3. Star points (hoshi)
        for &(sx, sy) in geom.star_points() {
            let center = geom.point_to_pixel(Point::new(sx, sy));
            let dot = Path::circle(center, geom.star_point_radius);
            frame.fill(&dot, self.theme.star_point_color);
        }

        // 4. Coordinate labels (A-T, 1-N)
        if geom.show_coordinates {
            let font_size = (geom.cell_size * 0.38).clamp(9.0, 14.0);
            let label_offset = geom.coord_margin * 0.38;

            for x in 0..grid_size {
                let char_label = BoardGeometry::column_label(x);
                let col_str = char_label.to_string();

                // Top label
                let top_pos = PixelPoint::new(
                    geom.grid_origin.x + (x as f32) * geom.cell_size,
                    geom.board_rect.y + label_offset,
                );
                frame.fill_text(Text {
                    content: col_str.clone(),
                    position: top_pos,
                    color: self.theme.coordinate_color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });

                // Bottom label
                let bot_pos = PixelPoint::new(
                    geom.grid_origin.x + (x as f32) * geom.cell_size,
                    geom.board_rect.y + geom.board_rect.height - label_offset,
                );
                frame.fill_text(Text {
                    content: col_str,
                    position: bot_pos,
                    color: self.theme.coordinate_color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });
            }

            for y in 0..grid_size {
                let row_num = geom.row_label(y);
                let row_str = row_num.to_string();

                // Left label
                let left_pos = PixelPoint::new(
                    geom.board_rect.x + label_offset,
                    geom.grid_origin.y + (y as f32) * geom.cell_size,
                );
                frame.fill_text(Text {
                    content: row_str.clone(),
                    position: left_pos,
                    color: self.theme.coordinate_color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });

                // Right label
                let right_pos = PixelPoint::new(
                    geom.board_rect.x + geom.board_rect.width - label_offset,
                    geom.grid_origin.y + (y as f32) * geom.cell_size,
                );
                frame.fill_text(Text {
                    content: row_str,
                    position: right_pos,
                    color: self.theme.coordinate_color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });
            }
        }
    }

    /// Layer 2: Draws placed black and white stones.
    pub fn render_stones(&self, geom: &BoardGeometry, frame: &mut Frame) {
        for &(pt, color) in &self.data.stones {
            let center = geom.point_to_pixel(pt);
            self.draw_single_stone(frame, center, geom.stone_radius, color, 1.0);
        }
    }

    /// Helper to render an individual stone (with 3D or flat styling).
    fn draw_single_stone(
        &self,
        frame: &mut Frame,
        center: PixelPoint,
        radius: f32,
        color: StoneColor,
        alpha: f32,
    ) {
        match self.stone_style {
            StoneRenderStyle::Realistic3D => {
                // Drop shadow
                if alpha > 0.8 {
                    let shadow_offset = PixelPoint::new(
                        center.x + radius * 0.06,
                        center.y + radius * 0.08,
                    );
                    let shadow_path = Path::circle(shadow_offset, radius * 0.98);
                    frame.fill(
                        &shadow_path,
                        Color::from_rgba(0.0, 0.0, 0.0, 0.25 * alpha),
                    );
                }

                // Base stone body
                let base_path = Path::circle(center, radius);
                let (base_color, highlight_color) = match color {
                    StoneColor::Black => (
                        self.theme.black_stone_color,
                        Color::from_rgba(1.0, 1.0, 1.0, 0.18 * alpha),
                    ),
                    StoneColor::White => (
                        self.theme.white_stone_color,
                        Color::from_rgba(1.0, 1.0, 1.0, 0.50 * alpha),
                    ),
                };

                let mut stone_color = base_color;
                stone_color.a *= alpha;
                frame.fill(&base_path, stone_color);

                // Subtle border for white stone definition
                if color == StoneColor::White {
                    frame.stroke(
                        &base_path,
                        Stroke::default()
                            .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.25 * alpha))
                            .with_width(1.0),
                    );
                }

                // Specular highlight at top-left
                let highlight_pos = PixelPoint::new(
                    center.x - radius * 0.26,
                    center.y - radius * 0.26,
                );
                let highlight_radius = radius * 0.28;
                let highlight_path = Path::circle(highlight_pos, highlight_radius);
                frame.fill(&highlight_path, highlight_color);
            }
            StoneRenderStyle::FlatModern => {
                let base_path = Path::circle(center, radius);
                let mut stone_color = match color {
                    StoneColor::Black => self.theme.black_stone_color,
                    StoneColor::White => self.theme.white_stone_color,
                };
                stone_color.a *= alpha;
                frame.fill(&base_path, stone_color);

                frame.stroke(
                    &base_path,
                    Stroke::default()
                        .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.35 * alpha))
                        .with_width(1.2),
                );
            }
        }
    }

    /// Dynamic Layers: Layer 3 (Ghost), Layer 4 (Markers), Layer 5 (Shapes), Layer 6 (AI Heatmap).
    pub fn render_dynamic(&self, geom: &BoardGeometry, frame: &mut Frame, state: &ProgramState) {
        // --- LAYER 6: AI HEATMAP / CANDIDATE MOVES (Drawn underneath ghost / markers) ---
        for (pt, heat) in &self.data.heatmap {
            let center = geom.point_to_pixel(*pt);
            self.draw_heatmap_badge(frame, center, geom.stone_radius, heat);
        }

        // --- LAYER 3: GHOST / PREVIEW STONE ---
        if let Some((ghost_pt, ghost_color)) = self
            .data
            .ghost_stone
            .filter(|(pt, _)| self.data.stone_at(*pt).is_none())
        {
            let center = geom.point_to_pixel(ghost_pt);
            self.draw_single_stone(
                frame,
                center,
                geom.stone_radius,
                ghost_color,
                self.theme.hover_alpha,
            );
        }

        // --- LAYER 4: MARKERS & ANNOTATIONS ---
        // 1. Explicit markers from data
        for (pt, marker) in &self.data.markers {
            let center = geom.point_to_pixel(*pt);
            let stone_opt = self.data.stone_at(*pt);
            let contrast_color = self.theme.marker_color_for(stone_opt);
            self.draw_marker(frame, center, geom.stone_radius, marker, contrast_color);
        }

        // 2. Automatic Last Move indicator (if specified in data and not already manually set)
        if let Some(last_pt) = self.data.last_move {
            let center = geom.point_to_pixel(last_pt);
            let stone_opt = self.data.stone_at(last_pt);
            let contrast_color = self.theme.marker_color_for(stone_opt);
            self.draw_marker(
                frame,
                center,
                geom.stone_radius,
                &Marker::LastMove,
                contrast_color,
            );
        }

        // --- LAYER 5: FREEHAND SHAPES & DRAGGING OVERLAYS ---
        for shape in &self.data.shapes {
            self.draw_freehand_shape(frame, geom, shape);
        }

        // Active live drag preview (e.g. arrow or line being drawn)
        if let Some(drag) = &state.active_drag {
            let from_pixel = geom.point_to_pixel(drag.start_point);
            let to_pixel = drag.current_pixel;
            let arrow_color = self.theme.arrow_color;

            self.draw_arrow_pixels(frame, from_pixel, to_pixel, arrow_color, 2.5);
        }
    }

    /// Renders a single marker at the given center point.
    fn draw_marker(
        &self,
        frame: &mut Frame,
        center: PixelPoint,
        radius: f32,
        marker: &Marker,
        color: Color,
    ) {
        let stroke_width = (radius * 0.12).clamp(1.5, 3.0);

        match marker {
            Marker::Circle => {
                let circle_r = radius * 0.45;
                let path = Path::circle(center, circle_r);
                frame.stroke(
                    &path,
                    Stroke::default().with_color(color).with_width(stroke_width),
                );
            }
            Marker::LastMove => {
                // Contrasting inner circle ring per specification and user instruction
                let ring_r = radius * 0.42;
                let path = Path::circle(center, ring_r);
                frame.stroke(
                    &path,
                    Stroke::default().with_color(color).with_width(stroke_width * 1.2),
                );
            }
            Marker::Triangle => {
                let s = radius * 0.85;
                let h = s * 0.866_025_4; // sqrt(3)/2
                let p_top = PixelPoint::new(center.x, center.y - h * (2.0 / 3.0));
                let p_left = PixelPoint::new(center.x - s / 2.0, center.y + h / 3.0);
                let p_right = PixelPoint::new(center.x + s / 2.0, center.y + h / 3.0);

                let path = Path::new(|builder| {
                    builder.move_to(p_top);
                    builder.line_to(p_left);
                    builder.line_to(p_right);
                    builder.close();
                });
                frame.stroke(
                    &path,
                    Stroke::default().with_color(color).with_width(stroke_width),
                );
            }
            Marker::Square => {
                let half_s = radius * 0.38;
                let top_left = PixelPoint::new(center.x - half_s, center.y - half_s);
                let size = Size::new(half_s * 2.0, half_s * 2.0);
                let path = Path::rectangle(top_left, size);
                frame.stroke(
                    &path,
                    Stroke::default().with_color(color).with_width(stroke_width),
                );
            }
            Marker::Cross => {
                let arm = radius * 0.38;
                let path = Path::new(|builder| {
                    builder.move_to(PixelPoint::new(center.x - arm, center.y - arm));
                    builder.line_to(PixelPoint::new(center.x + arm, center.y + arm));
                    builder.move_to(PixelPoint::new(center.x - arm, center.y + arm));
                    builder.line_to(PixelPoint::new(center.x + arm, center.y - arm));
                });
                frame.stroke(
                    &path,
                    Stroke::default().with_color(color).with_width(stroke_width),
                );
            }
            Marker::Text(txt) => {
                let font_size = if txt.len() <= 1 {
                    radius * 0.95
                } else if txt.len() == 2 {
                    radius * 0.75
                } else {
                    radius * 0.55
                };

                frame.fill_text(Text {
                    content: txt.clone(),
                    position: center,
                    color,
                    size: font_size.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..Default::default()
                });
            }
            Marker::Territory(terr_color) => {
                let half_s = radius * 0.28;
                let top_left = PixelPoint::new(center.x - half_s, center.y - half_s);
                let size = Size::new(half_s * 2.0, half_s * 2.0);
                let path = Path::rectangle(top_left, size);
                let fill_color = match terr_color {
                    StoneColor::Black => Color::from_rgba(0.08, 0.08, 0.09, 0.85),
                    StoneColor::White => Color::from_rgba(0.95, 0.95, 0.97, 0.85),
                };
                frame.fill(&path, fill_color);
                frame.stroke(
                    &path,
                    Stroke::default()
                        .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.4))
                        .with_width(1.0),
                );
            }
            Marker::CustomDot {
                color: dot_color,
                radius_scale,
            } => {
                let dot_r = (radius * radius_scale).max(1.0);
                let path = Path::circle(center, dot_r);
                frame.fill(&path, *dot_color);
            }
        }
    }

    /// Renders an AI heatmap candidate badge (winrate / playouts circle + text).
    fn draw_heatmap_badge(
        &self,
        frame: &mut Frame,
        center: PixelPoint,
        stone_radius: f32,
        heat: &HeatmapPoint,
    ) {
        // Calculate circle radius based on playout ratio (0.35 * r up to 0.85 * r)
        let badge_radius = stone_radius * (0.35 + 0.50 * heat.playout_ratio.clamp(0.0, 1.0));

        // Hue interpolation: winrate 0.0 (red) -> 0.5 (yellow/orange) -> 1.0 (blue/cyan)
        let winrate = heat.winrate.clamp(0.0, 1.0);
        let badge_color = if winrate < 0.5 {
            let t = winrate / 0.5;
            // Red (0.9, 0.2, 0.2) to Orange/Yellow (0.9, 0.75, 0.15)
            Color::from_rgba(0.9, 0.2 + 0.55 * t, 0.2 - 0.05 * t, 0.80)
        } else {
            let t = (winrate - 0.5) / 0.5;
            // Orange/Yellow (0.9, 0.75, 0.15) to Cyan/Blue (0.12, 0.55, 0.95)
            Color::from_rgba(0.9 - 0.78 * t, 0.75 - 0.20 * t, 0.15 + 0.80 * t, 0.85)
        };

        // Draw filled badge
        let path = Path::circle(center, badge_radius);
        frame.fill(&path, badge_color);
        frame.stroke(
            &path,
            Stroke::default()
                .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.90))
                .with_width(1.2),
        );

        // Text label: custom label or formatted winrate
        let label_text = if let Some(custom) = &heat.label {
            custom.clone()
        } else if let Some(lead) = heat.score_lead {
            format!("{lead:+.1}")
        } else {
            format!("{:.0}%", winrate * 100.0)
        };

        let font_size = (badge_radius * 0.75).clamp(7.0, 13.0);
        frame.fill_text(Text {
            content: label_text,
            position: center,
            color: Color::WHITE,
            size: font_size.into(),
            align_x: Horizontal::Center.into(),
            align_y: Vertical::Center,
            ..Default::default()
        });
    }

    /// Renders freehand lines, arrows, and selection rectangles.
    fn draw_freehand_shape(&self, frame: &mut Frame, geom: &BoardGeometry, shape: &FreehandShape) {
        match shape {
            FreehandShape::Line {
                from,
                to,
                color,
                width,
            } => {
                let p1 = geom.point_to_pixel(*from);
                let p2 = geom.point_to_pixel(*to);
                let line_path = Path::line(p1, p2);
                let c = color.unwrap_or(self.theme.arrow_color);
                let w = width.unwrap_or(2.5);
                frame.stroke(&line_path, Stroke::default().with_color(c).with_width(w));
            }
            FreehandShape::Arrow {
                from,
                to,
                color,
                width,
            } => {
                let p1 = geom.point_to_pixel(*from);
                let p2 = geom.point_to_pixel(*to);
                let c = color.unwrap_or(self.theme.arrow_color);
                let w = width.unwrap_or(2.5);
                self.draw_arrow_pixels(frame, p1, p2, c, w);
            }
            FreehandShape::SelectionRect { from, to, color } => {
                let p1 = geom.point_to_pixel(*from);
                let p2 = geom.point_to_pixel(*to);
                let min_x = p1.x.min(p2.x) - geom.stone_radius;
                let min_y = p1.y.min(p2.y) - geom.stone_radius;
                let max_x = p1.x.max(p2.x) + geom.stone_radius;
                let max_y = p1.y.max(p2.y) + geom.stone_radius;

                let rect = Rectangle::new(
                    PixelPoint::new(min_x, min_y),
                    Size::new(max_x - min_x, max_y - min_y),
                );
                let path = Path::rectangle(rect.position(), rect.size());
                let c = color.unwrap_or(self.theme.selection_color);
                frame.fill(&path, c);
                frame.stroke(
                    &path,
                    Stroke::default()
                        .with_color(Color { a: 0.85, ..c })
                        .with_width(1.5),
                );
            }
        }
    }

    /// Low-level helper to draw a crisp directed arrow between two pixel coordinates.
    fn draw_arrow_pixels(
        &self,
        frame: &mut Frame,
        from: PixelPoint,
        to: PixelPoint,
        color: Color,
        line_width: f32,
    ) {
        let dx = to.x - from.x;
        let dy = to.y - from.y;
        let len = (dx * dx + dy * dy).sqrt();

        if len < 3.0 {
            return;
        }

        let ux = dx / len;
        let uy = dy / len;
        let nx = -uy;
        let ny = ux;

        let head_len = (len * 0.35).clamp(8.0, 16.0);
        let head_width = head_len * 0.55;

        let base_x = to.x - ux * head_len;
        let base_y = to.y - uy * head_len;

        // Shaft
        let shaft = Path::line(from, PixelPoint::new(base_x, base_y));
        frame.stroke(
            &shaft,
            Stroke::default().with_color(color).with_width(line_width),
        );

        // Arrow head triangle
        let head_path = Path::new(|builder| {
            builder.move_to(to);
            builder.line_to(PixelPoint::new(
                base_x + nx * head_width,
                base_y + ny * head_width,
            ));
            builder.line_to(PixelPoint::new(
                base_x - nx * head_width,
                base_y - ny * head_width,
            ));
            builder.close();
        });
        frame.fill(&head_path, color);
    }
}

impl<'a, Message: 'a> Program<Message, Theme, Renderer> for BoardProgram<'a, Message> {
    type State = ProgramState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<Action<Message>> {
        let geom = BoardGeometry::new(bounds, self.data.size.size(), self.data.show_coordinates);
        let publish_event = |event: BoardEvent| -> Option<Action<Message>> {
            self.on_event.as_ref().map(|f| Action::publish(f(event)))
        };

        match event {
            iced::Event::Mouse(mouse_event) => match mouse_event {
                mouse::Event::CursorMoved { .. } => {
                    let cursor_pos = cursor.position_in(bounds);
                    let point_opt = cursor_pos.and_then(|pos| geom.pixel_to_point(pos, geom.default_hitbox_tolerance()));

                    if let Some(drag) = &mut state.active_drag {
                        if let Some(pos) = cursor_pos {
                            drag.current_pixel = pos;
                            drag.target_point = point_opt;

                            return publish_event(BoardEvent::Dragged {
                                from: drag.start_point,
                                to: point_opt,
                                current_pixel: pos,
                                modifiers: drag.modifiers,
                            });
                        }
                    }

                    if state.hovered_point != point_opt {
                        state.hovered_point = point_opt;
                        return publish_event(BoardEvent::Hovered(point_opt));
                    }
                }
                mouse::Event::ButtonPressed(button) => {
                    if let Some(cursor_pos) = cursor.position_in(bounds) {
                        if let Some(point) =
                            geom.pixel_to_point(cursor_pos, geom.default_hitbox_tolerance())
                        {
                            let m_btn = MouseButton::from(*button);
                            let mods = state.modifiers;

                            // If Shift or Control is held, initiate a drag gesture for shapes
                            if mods.shift || mods.control {
                                state.active_drag = Some(DragState::new(
                                    point,
                                    m_btn,
                                    mods,
                                    cursor_pos,
                                ));
                                return publish_event(BoardEvent::DragStarted {
                                    point,
                                    button: m_btn,
                                    modifiers: mods,
                                });
                            }

                            return publish_event(BoardEvent::Clicked {
                                point,
                                button: m_btn,
                                modifiers: mods,
                            });
                        }
                    }
                }
                mouse::Event::ButtonReleased(button) => {
                    if let Some(drag) = state.active_drag.take() {
                        let m_btn = MouseButton::from(*button);
                        if let Some(to_point) = drag.target_point {
                            return publish_event(BoardEvent::DragEnded {
                                from: drag.start_point,
                                to: to_point,
                                button: m_btn,
                                modifiers: drag.modifiers,
                            });
                        } else {
                            return publish_event(BoardEvent::DragCanceled);
                        }
                    }
                }
                mouse::Event::CursorLeft => {
                    if state.active_drag.take().is_some() {
                        return publish_event(BoardEvent::DragCanceled);
                    }
                    if state.hovered_point.is_some() {
                        state.hovered_point = None;
                        return publish_event(BoardEvent::Hovered(None));
                    }
                }
                _ => {}
            },
            iced::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(mods)) => {
                state.modifiers = Modifiers::from(*mods);
            }
            _ => {}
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
        let geom = BoardGeometry::new(bounds, self.data.size.size(), self.data.show_coordinates);

        let grid_geom = if let Some(cache) = self.cache {
            cache.grid_cache.draw(renderer, bounds.size(), |frame| {
                self.render_grid(&geom, frame);
            })
        } else {
            let mut frame = Frame::new(renderer, bounds.size());
            self.render_grid(&geom, &mut frame);
            frame.into_geometry()
        };

        let stones_geom = if let Some(cache) = self.cache {
            cache.stones_cache.draw(renderer, bounds.size(), |frame| {
                self.render_stones(&geom, frame);
            })
        } else {
            let mut frame = Frame::new(renderer, bounds.size());
            self.render_stones(&geom, &mut frame);
            frame.into_geometry()
        };

        let mut dynamic_frame = Frame::new(renderer, bounds.size());
        self.render_dynamic(&geom, &mut dynamic_frame, state);
        let dynamic_geom = dynamic_frame.into_geometry();

        vec![grid_geom, stones_geom, dynamic_geom]
    }
}
