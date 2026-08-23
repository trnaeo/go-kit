use iced::{Point, Rectangle, Size};
use crate::types::{ChartDataPoint, ChartMode};

/// Default margins around the chart plot area for axes, labels, and marker overflow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartMargins {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Default for ChartMargins {
    fn default() -> Self {
        Self {
            left: 32.0,
            right: 12.0,
            top: 12.0,
            bottom: 22.0,
        }
    }
}

impl ChartMargins {
    /// Zero margins for full-bleed minimal embed rendering.
    pub fn zero() -> Self {
        Self {
            left: 0.0,
            right: 0.0,
            top: 0.0,
            bottom: 0.0,
        }
    }

    /// Compact margins for small widgets.
    pub fn compact() -> Self {
        Self {
            left: 24.0,
            right: 6.0,
            top: 6.0,
            bottom: 16.0,
        }
    }
}

/// Geometry helper calculating coordinate transformations between game data and canvas pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartGeometry {
    /// Full widget bounding rectangle.
    pub bounds: Rectangle,
    /// Usable plot rectangle where graph lines and fills are drawn.
    pub plot_rect: Rectangle,
    /// Total number of move slots represented along the X axis.
    pub total_steps: usize,
    /// Symmetric maximum amplitude for ScoreLead mode (i.e. range is `[-score_max, +score_max]`).
    pub score_max: f32,
    /// Active visualization mode.
    pub mode: ChartMode,
    /// Margins applied to the bounds.
    pub margins: ChartMargins,
}

impl ChartGeometry {
    /// Computes layout geometry from bounding box, total steps, and score span.
    pub fn new(
        bounds: Rectangle,
        max_move: usize,
        min_max_score: (f32, f32),
        mode: ChartMode,
        show_labels: bool,
    ) -> Self {
        let margins = if show_labels {
            ChartMargins::default()
        } else {
            ChartMargins::compact()
        };

        let plot_x = margins.left;
        let plot_y = margins.top;
        let plot_width = (bounds.width - margins.left - margins.right).max(10.0);
        let plot_height = (bounds.height - margins.top - margins.bottom).max(10.0);

        let plot_rect = Rectangle::new(Point::new(plot_x, plot_y), Size::new(plot_width, plot_height));
        let local_bounds = Rectangle::new(Point::ORIGIN, bounds.size());

        // Always guarantee at least 20 steps for a clean initial empty/short board timeline
        let total_steps = max_move.max(20);

        // Symmetric amplitude around 0.0 for ScoreLead
        let abs_min = min_max_score.0.abs();
        let abs_max = min_max_score.1.abs();
        let raw_max = abs_min.max(abs_max).max(6.0);
        // Round up to nearest even number or multiple of 5 for nice tick marks
        let score_max = (raw_max.ceil() as u32 + (raw_max.ceil() as u32 % 2)) as f32;

        Self {
            bounds: local_bounds,
            plot_rect,
            total_steps,
            score_max,
            mode,
            margins,
        }
    }

    /// Converts a move number into an X pixel coordinate.
    pub fn step_to_pixel_x(&self, move_number: usize) -> f32 {
        if self.total_steps == 0 {
            return self.plot_rect.x;
        }

        let ratio = (move_number as f32 / self.total_steps as f32).clamp(0.0, 1.0);
        self.plot_rect.x + ratio * self.plot_rect.width
    }

    /// Converts an X pixel coordinate into the closest move number.
    /// Returns `None` if the pixel is outside the hitbox tolerance of the plot area.
    pub fn pixel_x_to_step(&self, pixel_x: f32, tolerance: f32) -> Option<usize> {
        let min_x = self.plot_rect.x - tolerance;
        let max_x = self.plot_rect.x + self.plot_rect.width + tolerance;

        if pixel_x < min_x || pixel_x > max_x {
            return None;
        }

        let clamped_x = pixel_x.clamp(self.plot_rect.x, self.plot_rect.x + self.plot_rect.width);
        let ratio = (clamped_x - self.plot_rect.x) / self.plot_rect.width;
        let step = (ratio * self.total_steps as f32).round() as usize;

        Some(step.min(self.total_steps))
    }

    /// Converts a normalized Winrate (0.0 ..= 1.0) to Y pixel coordinate.
    pub fn winrate_to_pixel_y(&self, winrate: f32) -> f32 {
        let clamped = winrate.clamp(0.0, 1.0);
        // 1.0 (Black 100%) is at the top of the plot_rect, 0.0 is at the bottom
        self.plot_rect.y + (1.0 - clamped) * self.plot_rect.height
    }

    /// Converts a Score Lead value (-score_max ..= +score_max) to Y pixel coordinate.
    pub fn score_to_pixel_y(&self, score: f32) -> f32 {
        let clamped = score.clamp(-self.score_max, self.score_max);
        // Normalized 0.0 .. 1.0 where 1.0 is +score_max (top) and 0.0 is -score_max (bottom)
        let normalized = (clamped + self.score_max) / (2.0 * self.score_max);
        self.plot_rect.y + (1.0 - normalized) * self.plot_rect.height
    }

    /// Returns the pixel position of a data point for the current mode.
    pub fn point_to_pixel(&self, point: &ChartDataPoint) -> Point {
        let x = self.step_to_pixel_x(point.move_number);
        let y = match self.mode {
            ChartMode::Winrate => self.winrate_to_pixel_y(point.winrate),
            ChartMode::ScoreLead => self.score_to_pixel_y(point.score_lead),
        };
        Point::new(x, y)
    }

    /// Returns the Y pixel coordinate of the central baseline (50% Winrate or 0.0 ScoreLead).
    pub fn baseline_pixel_y(&self) -> f32 {
        self.plot_rect.y + 0.5 * self.plot_rect.height
    }

    /// Calculates suitable X-axis tick intervals (every N moves) based on total game length.
    pub fn x_tick_step(&self) -> usize {
        if self.total_steps <= 25 {
            5
        } else if self.total_steps <= 60 {
            10
        } else if self.total_steps <= 150 {
            20
        } else if self.total_steps <= 300 {
            50
        } else {
            100
        }
    }

    /// Returns a list of (step_number, pixel_x) for X-axis grid lines and labels.
    pub fn x_ticks(&self) -> Vec<(usize, f32)> {
        let step_interval = self.x_tick_step();
        let mut ticks = Vec::new();
        let mut step = 0;

        while step <= self.total_steps {
            ticks.push((step, self.step_to_pixel_x(step)));
            step += step_interval;
        }

        // Ensure the last step is represented if total_steps is sufficiently far from last tick
        if let Some(&(last_step, _)) = ticks.last()
            && self.total_steps > last_step + (step_interval / 2)
        {
            ticks.push((self.total_steps, self.step_to_pixel_x(self.total_steps)));
        }

        ticks
    }

    /// Returns a list of (label, pixel_y, is_baseline) for horizontal Y-axis grid lines and labels.
    pub fn y_ticks(&self) -> Vec<(String, f32, bool)> {
        let mut ticks = Vec::new();

        match self.mode {
            ChartMode::Winrate => {
                // 100%, 75%, 50% (baseline), 25%, 0%
                ticks.push(("100%".to_string(), self.winrate_to_pixel_y(1.0), false));
                ticks.push(("75%".to_string(), self.winrate_to_pixel_y(0.75), false));
                ticks.push(("50%".to_string(), self.winrate_to_pixel_y(0.50), true));
                ticks.push(("25%".to_string(), self.winrate_to_pixel_y(0.25), false));
                ticks.push(("0%".to_string(), self.winrate_to_pixel_y(0.0), false));
            }
            ChartMode::ScoreLead => {
                let half_max = (self.score_max / 2.0).round();
                ticks.push((
                    format!("+{}", self.score_max as i32),
                    self.score_to_pixel_y(self.score_max),
                    false,
                ));
                if half_max > 0.0 {
                    ticks.push((
                        format!("+{}", half_max as i32),
                        self.score_to_pixel_y(half_max),
                        false,
                    ));
                }
                ticks.push(("0".to_string(), self.score_to_pixel_y(0.0), true));
                if half_max > 0.0 {
                    ticks.push((
                        format!("-{}", half_max as i32),
                        self.score_to_pixel_y(-half_max),
                        false,
                    ));
                }
                ticks.push((
                    format!("-{}", self.score_max as i32),
                    self.score_to_pixel_y(-self.score_max),
                    false,
                ));
            }
        }

        ticks
    }
}
