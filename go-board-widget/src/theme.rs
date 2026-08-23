use iced::Color;
use crate::types::StoneColor;

/// Visual theme and styling options for the Go board widget.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardTheme {
    /// Board background color.
    pub board_background: Color,
    /// Grid line color.
    pub grid_line_color: Color,
    /// Grid line stroke width.
    pub grid_line_width: f32,
    /// Star points (hoshi) color.
    pub star_point_color: Color,
    /// Coordinate text color.
    pub coordinate_color: Color,
    /// Black stone fill color.
    pub black_stone_color: Color,
    /// White stone fill color.
    pub white_stone_color: Color,
    /// Border stroke color around stones.
    pub stone_border_color: Color,
    /// Opacity of the ghost stone preview (0.0 to 1.0).
    pub hover_alpha: f32,
    /// Marker color when placed on a Black stone (high contrast).
    pub marker_on_black: Color,
    /// Marker color when placed on a White stone (high contrast).
    pub marker_on_white: Color,
    /// Marker color when placed on an empty intersection.
    pub marker_on_empty: Color,
    /// Default arrow and line overlay color.
    pub arrow_color: Color,
    /// Selection box and active drag color.
    pub selection_color: Color,
}

impl Default for BoardTheme {
    fn default() -> Self {
        Self::kaya()
    }
}

impl BoardTheme {
    /// Traditional Japanese Kaya wood board theme.
    pub fn kaya() -> Self {
        Self {
            board_background: Color::from_rgb(0.86, 0.68, 0.42), // #DCAD6B warm wood
            grid_line_color: Color::from_rgba(0.12, 0.08, 0.04, 0.90),
            grid_line_width: 1.0,
            star_point_color: Color::from_rgba(0.12, 0.08, 0.04, 0.95),
            coordinate_color: Color::from_rgba(0.25, 0.18, 0.10, 0.95),
            black_stone_color: Color::from_rgb(0.08, 0.08, 0.09),
            white_stone_color: Color::from_rgb(0.96, 0.96, 0.97),
            stone_border_color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            hover_alpha: 0.45,
            marker_on_black: Color::from_rgb(0.95, 0.95, 0.95),
            marker_on_white: Color::from_rgb(0.10, 0.10, 0.10),
            marker_on_empty: Color::from_rgb(0.15, 0.10, 0.05),
            arrow_color: Color::from_rgba(0.10, 0.45, 0.90, 0.85),
            selection_color: Color::from_rgba(0.10, 0.50, 0.95, 0.30),
        }
    }

    /// Bright yellow-gold Shin-Kaya theme.
    pub fn shin_kaya() -> Self {
        Self {
            board_background: Color::from_rgb(0.92, 0.76, 0.48),
            grid_line_color: Color::from_rgba(0.18, 0.12, 0.06, 0.90),
            grid_line_width: 1.0,
            star_point_color: Color::from_rgba(0.18, 0.12, 0.06, 0.95),
            coordinate_color: Color::from_rgba(0.30, 0.22, 0.12, 0.95),
            black_stone_color: Color::from_rgb(0.08, 0.08, 0.09),
            white_stone_color: Color::from_rgb(0.96, 0.96, 0.97),
            stone_border_color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            hover_alpha: 0.45,
            marker_on_black: Color::from_rgb(0.95, 0.95, 0.95),
            marker_on_white: Color::from_rgb(0.10, 0.10, 0.10),
            marker_on_empty: Color::from_rgb(0.20, 0.14, 0.08),
            arrow_color: Color::from_rgba(0.12, 0.50, 0.95, 0.85),
            selection_color: Color::from_rgba(0.12, 0.55, 0.95, 0.30),
        }
    }

    /// Modern dark mode theme with slate-tinted board.
    pub fn dark_slate() -> Self {
        Self {
            board_background: Color::from_rgb(0.14, 0.16, 0.20),
            grid_line_color: Color::from_rgba(0.45, 0.50, 0.60, 0.80),
            grid_line_width: 1.0,
            star_point_color: Color::from_rgba(0.65, 0.72, 0.85, 0.95),
            coordinate_color: Color::from_rgba(0.60, 0.65, 0.75, 0.90),
            black_stone_color: Color::from_rgb(0.05, 0.05, 0.06),
            white_stone_color: Color::from_rgb(0.92, 0.94, 0.96),
            stone_border_color: Color::from_rgba(0.5, 0.6, 0.7, 0.4),
            hover_alpha: 0.45,
            marker_on_black: Color::from_rgb(0.95, 0.95, 0.95),
            marker_on_white: Color::from_rgb(0.10, 0.10, 0.10),
            marker_on_empty: Color::from_rgb(0.80, 0.85, 0.95),
            arrow_color: Color::from_rgba(0.30, 0.70, 1.0, 0.90),
            selection_color: Color::from_rgba(0.30, 0.70, 1.0, 0.35),
        }
    }

    /// Minimalist flat light theme.
    pub fn flat_light() -> Self {
        Self {
            board_background: Color::from_rgb(0.96, 0.95, 0.93),
            grid_line_color: Color::from_rgba(0.20, 0.20, 0.22, 0.85),
            grid_line_width: 1.0,
            star_point_color: Color::from_rgba(0.20, 0.20, 0.22, 0.95),
            coordinate_color: Color::from_rgba(0.35, 0.35, 0.38, 0.95),
            black_stone_color: Color::from_rgb(0.12, 0.12, 0.13),
            white_stone_color: Color::from_rgb(1.0, 1.0, 1.0),
            stone_border_color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
            hover_alpha: 0.45,
            marker_on_black: Color::from_rgb(1.0, 1.0, 1.0),
            marker_on_white: Color::from_rgb(0.12, 0.12, 0.13),
            marker_on_empty: Color::from_rgb(0.25, 0.25, 0.28),
            arrow_color: Color::from_rgba(0.15, 0.45, 0.85, 0.85),
            selection_color: Color::from_rgba(0.15, 0.45, 0.85, 0.25),
        }
    }

    /// Returns high-contrast marker color based on the stone present at the intersection.
    pub fn marker_color_for(&self, stone: Option<StoneColor>) -> Color {
        match stone {
            Some(StoneColor::Black) => self.marker_on_black,
            Some(StoneColor::White) => self.marker_on_white,
            None => self.marker_on_empty,
        }
    }
}

/// Rendering style for Go stones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StoneRenderStyle {
    /// Realistic shading with radial gradient, subtle highlight and shadow.
    #[default]
    Realistic3D,
    /// Clean flat modern appearance with crisp border.
    FlatModern,
}
