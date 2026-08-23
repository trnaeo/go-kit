use iced::Color;
use crate::types::MistakeSeverity;

/// Visual palette and styling options for the evaluation chart widget.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartTheme {
    /// Background color of the entire chart area.
    pub background: Color,
    /// Subtle background color for the plot rectangle.
    pub plot_background: Color,
    /// Color of horizontal and vertical grid lines.
    pub grid_line_color: Color,
    /// Width of standard grid lines in pixels.
    pub grid_line_width: f32,
    /// Color of the prominent central baseline (50% Winrate or 0.0 ScoreLead).
    pub center_line_color: Color,
    /// Width of the central baseline in pixels.
    pub center_line_width: f32,
    /// Color of the main curve stroke for Winrate mode.
    pub winrate_curve_color: Color,
    /// Color of the main curve stroke for ScoreLead mode.
    pub score_curve_color: Color,
    /// Thickness of the main evaluation curve in pixels.
    pub curve_width: f32,
    /// Fill color for the region above baseline (Black's advantage).
    pub black_advantage_fill: Color,
    /// Fill color for the region below baseline (White's advantage).
    pub white_advantage_fill: Color,
    /// Marker color for minor inaccuracies.
    pub inaccuracy_color: Color,
    /// Marker color for noticeable mistakes.
    pub mistake_color: Color,
    /// Marker color for critical blunders.
    pub blunder_color: Color,
    /// Radius of mistake indicator dots in pixels.
    pub blunder_marker_radius: f32,
    /// Color of the vertical Playhead bar showing current board move.
    pub playhead_color: Color,
    /// Width of the Playhead bar in pixels.
    pub playhead_width: f32,
    /// Color of the interactive hover cursor guide line.
    pub hover_guide_color: Color,
    /// Color of the interactive hover point halo.
    pub hover_dot_color: Color,
    /// Color of axis labels and tick numbers.
    pub label_color: Color,
    /// Font size for axis labels.
    pub font_size: f32,
}

impl Default for ChartTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl ChartTheme {
    /// Modern dark theme tailored for dark Go GUIs (e.g. KataGo / AI analysis).
    pub fn dark() -> Self {
        Self {
            background: Color::from_rgb(0.09, 0.10, 0.13),
            plot_background: Color::from_rgba(0.12, 0.14, 0.18, 0.6),
            grid_line_color: Color::from_rgba(0.40, 0.45, 0.55, 0.25),
            grid_line_width: 1.0,
            center_line_color: Color::from_rgba(0.70, 0.75, 0.85, 0.70),
            center_line_width: 1.5,
            winrate_curve_color: Color::from_rgb(0.35, 0.70, 0.95),
            score_curve_color: Color::from_rgb(0.40, 0.80, 0.60),
            curve_width: 2.0,
            black_advantage_fill: Color::from_rgba(0.12, 0.13, 0.16, 0.90),
            white_advantage_fill: Color::from_rgba(0.65, 0.70, 0.78, 0.75),
            inaccuracy_color: Color::from_rgb(0.95, 0.78, 0.20),
            mistake_color: Color::from_rgb(0.96, 0.50, 0.18),
            blunder_color: Color::from_rgb(0.95, 0.20, 0.20),
            blunder_marker_radius: 4.5,
            playhead_color: Color::from_rgb(0.30, 0.65, 1.0),
            playhead_width: 2.0,
            hover_guide_color: Color::from_rgba(1.0, 1.0, 1.0, 0.45),
            hover_dot_color: Color::from_rgb(1.0, 0.85, 0.30),
            label_color: Color::from_rgba(0.65, 0.70, 0.80, 0.85),
            font_size: 11.0,
        }
    }

    /// Clean light theme inspired by scoring example graphics.
    pub fn light() -> Self {
        Self {
            background: Color::from_rgb(0.97, 0.98, 0.99),
            plot_background: Color::from_rgba(1.0, 1.0, 1.0, 0.9),
            grid_line_color: Color::from_rgba(0.70, 0.75, 0.82, 0.4),
            grid_line_width: 1.0,
            center_line_color: Color::from_rgba(0.20, 0.25, 0.35, 0.85),
            center_line_width: 1.5,
            winrate_curve_color: Color::from_rgb(0.12, 0.35, 0.65),
            score_curve_color: Color::from_rgb(0.15, 0.55, 0.35),
            curve_width: 2.0,
            black_advantage_fill: Color::from_rgba(0.15, 0.16, 0.18, 0.88),
            white_advantage_fill: Color::from_rgba(0.55, 0.60, 0.66, 0.70),
            inaccuracy_color: Color::from_rgb(0.90, 0.68, 0.10),
            mistake_color: Color::from_rgb(0.90, 0.42, 0.12),
            blunder_color: Color::from_rgb(0.90, 0.15, 0.15),
            blunder_marker_radius: 4.5,
            playhead_color: Color::from_rgb(0.10, 0.45, 0.85),
            playhead_width: 2.0,
            hover_guide_color: Color::from_rgba(0.2, 0.3, 0.4, 0.5),
            hover_dot_color: Color::from_rgb(0.95, 0.2, 0.2),
            label_color: Color::from_rgba(0.40, 0.45, 0.55, 0.90),
            font_size: 11.0,
        }
    }

    /// Slate theme matching the visual reference (`go-chart-widget_scoring_example.png`).
    pub fn slate() -> Self {
        Self {
            background: Color::TRANSPARENT,
            plot_background: Color::TRANSPARENT,
            grid_line_color: Color::from_rgba(0.50, 0.55, 0.65, 0.3),
            grid_line_width: 1.0,
            center_line_color: Color::from_rgba(0.30, 0.35, 0.45, 0.9),
            center_line_width: 1.5,
            winrate_curve_color: Color::from_rgb(0.10, 0.35, 0.60),
            score_curve_color: Color::from_rgb(0.10, 0.35, 0.60),
            curve_width: 1.8,
            black_advantage_fill: Color::from_rgba(0.13, 0.14, 0.17, 0.92),
            white_advantage_fill: Color::from_rgba(0.48, 0.52, 0.58, 0.75),
            inaccuracy_color: Color::from_rgb(0.95, 0.75, 0.20),
            mistake_color: Color::from_rgb(0.95, 0.45, 0.15),
            blunder_color: Color::from_rgb(0.92, 0.12, 0.12),
            blunder_marker_radius: 4.5,
            playhead_color: Color::from_rgba(0.15, 0.20, 0.28, 0.9),
            playhead_width: 2.0,
            hover_guide_color: Color::from_rgba(0.3, 0.4, 0.5, 0.5),
            hover_dot_color: Color::from_rgb(0.92, 0.12, 0.12),
            label_color: Color::from_rgba(0.45, 0.50, 0.60, 0.95),
            font_size: 10.5,
        }
    }

    /// Resolves the marker color for a given mistake severity.
    pub fn mistake_color(&self, severity: MistakeSeverity) -> Color {
        match severity {
            MistakeSeverity::Inaccuracy => self.inaccuracy_color,
            MistakeSeverity::Mistake => self.mistake_color,
            MistakeSeverity::Blunder => self.blunder_color,
        }
    }
}
