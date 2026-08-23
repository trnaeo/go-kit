use iced::{Point as PixelPoint, Rectangle, Size};
use crate::types::Point;

/// Pre-calculated board star points (hoshi) for standard Go boards.
pub const STAR_POINTS_19: &[(u8, u8)] = &[
    (3, 3), (9, 3), (15, 3),
    (3, 9), (9, 9), (15, 9),
    (3, 15), (9, 15), (15, 15),
];

pub const STAR_POINTS_13: &[(u8, u8)] = &[
    (3, 3), (9, 3),
    (6, 6),
    (3, 9), (9, 9),
];

pub const STAR_POINTS_9: &[(u8, u8)] = &[
    (2, 2), (6, 2),
    (4, 4),
    (2, 6), (6, 6),
];

/// Computes geometric layout parameters for drawing a Go board on an Iced canvas.
/// Note: All coordinates are in local Canvas frame space (0,0 is the top-left of the canvas).
#[derive(Debug, Clone, Copy)]
pub struct BoardGeometry {
    pub board_size: u8,
    pub bounds: Rectangle,
    pub board_rect: Rectangle,
    pub grid_origin: PixelPoint,
    pub cell_size: f32,
    pub stone_radius: f32,
    pub star_point_radius: f32,
    pub show_coordinates: bool,
    pub coord_margin: f32,
}

impl BoardGeometry {
    /// Constructs geometric parameters from canvas bounds, board size, and coordinate settings.
    pub fn new(bounds: Rectangle, board_size: u8, show_coordinates: bool) -> Self {
        let size = board_size.max(2);
        let min_dim = bounds.width.min(bounds.height).max(10.0);
        let padding = (min_dim * 0.01).clamp(2.0, 8.0);

        let total_board_size = (min_dim - padding * 2.0).max(10.0);
        // Calculate local canvas position (0..bounds.width, 0..bounds.height)
        let board_x = (bounds.width - total_board_size) / 2.0;
        let board_y = (bounds.height - total_board_size) / 2.0;
        let board_rect = Rectangle::new(
            PixelPoint::new(board_x, board_y),
            Size::new(total_board_size, total_board_size),
        );

        let grid_cells = (size - 1) as f32;
        // Border margin in cell units:
        // With coordinates: 1.25 cell (0.50 stone radius + 0.50 label + 0.25 outer wood border)
        // Without coordinates: 0.65 cell (0.48 stone radius + 0.17 outer wood border)
        let border_cell_units = if show_coordinates { 1.25 } else { 0.65 };
        let cell_size = total_board_size / (grid_cells + 2.0 * border_cell_units);
        let coord_margin = border_cell_units * cell_size;

        let grid_origin = PixelPoint::new(
            board_x + coord_margin,
            board_y + coord_margin,
        );

        let stone_radius = (cell_size * 0.475).max(1.0);
        let star_point_radius = (cell_size * 0.09).clamp(2.0, 5.0);

        Self {
            board_size: size,
            bounds,
            board_rect,
            grid_origin,
            cell_size,
            stone_radius,
            star_point_radius,
            show_coordinates,
            coord_margin,
        }
    }

    /// Converts a logical board coordinate (Point) to local pixel coordinates on the canvas.
    #[inline]
    pub fn point_to_pixel(&self, point: Point) -> PixelPoint {
        PixelPoint::new(
            self.grid_origin.x + (point.x as f32) * self.cell_size,
            self.grid_origin.y + (point.y as f32) * self.cell_size,
        )
    }

    /// Converts a local pixel coordinate from canvas to the nearest board intersection,
    /// within the given tolerance distance (hitbox).
    pub fn pixel_to_point(&self, pixel: PixelPoint, tolerance: f32) -> Option<Point> {
        let rx = (pixel.x - self.grid_origin.x) / self.cell_size;
        let ry = (pixel.y - self.grid_origin.y) / self.cell_size;

        let ix = rx.round() as i32;
        let iy = ry.round() as i32;

        if ix < 0 || ix >= self.board_size as i32 || iy < 0 || iy >= self.board_size as i32 {
            return None;
        }

        let nearest_pixel = PixelPoint::new(
            self.grid_origin.x + (ix as f32) * self.cell_size,
            self.grid_origin.y + (iy as f32) * self.cell_size,
        );

        let dx = pixel.x - nearest_pixel.x;
        let dy = pixel.y - nearest_pixel.y;
        let dist_sq = dx * dx + dy * dy;

        if dist_sq <= tolerance * tolerance {
            Some(Point::new(ix as u8, iy as u8))
        } else {
            None
        }
    }

    /// Returns the standard default click tolerance for this geometry (45% of cell size).
    #[inline]
    pub fn default_hitbox_tolerance(&self) -> f32 {
        self.cell_size * 0.45
    }

    /// Returns star points (hoshi) for the configured board size.
    pub fn star_points(&self) -> &'static [(u8, u8)] {
        match self.board_size {
            19 => STAR_POINTS_19,
            13 => STAR_POINTS_13,
            9 => STAR_POINTS_9,
            _ => &[],
        }
    }

    /// Formats a column index (0-based) into a standard Go coordinate character (A..T, skipping I).
    pub fn column_label(x: u8) -> char {
        match x {
            0..=7 => (b'A' + x) as char,
            8..=24 => (b'A' + x + 1) as char,
            _ => '?',
        }
    }

    /// Formats a row index (0-based from top) into standard Go 1-based row number from bottom.
    #[inline]
    pub fn row_label(&self, y: u8) -> u8 {
        self.board_size.saturating_sub(y)
    }
}
