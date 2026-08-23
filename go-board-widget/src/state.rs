use iced::widget::canvas::Cache;
use crate::markers::{FreehandShape, HeatmapPoint, Marker};
use crate::types::{BoardSize, Point, StoneColor};

/// Complete presentation state of a Go board, passed to the widget for rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardData {
    /// Board dimension (e.g. 19 for 19x19).
    pub size: BoardSize,
    /// Placed stones on the board.
    pub stones: Vec<(Point, StoneColor)>,
    /// Optional preview / ghost stone hovered by the user.
    pub ghost_stone: Option<(Point, StoneColor)>,
    /// Visual markers / annotations on intersections.
    pub markers: Vec<(Point, Marker)>,
    /// Freehand shapes (lines, arrows, selections).
    pub shapes: Vec<FreehandShape>,
    /// AI Heatmap / candidate move evaluations.
    pub heatmap: Vec<(Point, HeatmapPoint)>,
    /// Last played move for automatic contrasting highlight ring.
    pub last_move: Option<Point>,
    /// Whether to display coordinate labels (A-T, 1-19).
    pub show_coordinates: bool,
}

impl Default for BoardData {
    fn default() -> Self {
        Self::new(BoardSize::Nineteen)
    }
}

impl BoardData {
    /// Creates a new empty board data with the given board size.
    pub fn new(size: impl Into<BoardSize>) -> Self {
        Self {
            size: size.into(),
            stones: Vec::new(),
            ghost_stone: None,
            markers: Vec::new(),
            shapes: Vec::new(),
            heatmap: Vec::new(),
            last_move: None,
            show_coordinates: true,
        }
    }

    /// Sets whether coordinate labels (A-T, 1-19) are displayed.
    pub fn with_coordinates(mut self, show: bool) -> Self {
        self.show_coordinates = show;
        self
    }

    /// Sets the list of placed stones.
    pub fn with_stones(mut self, stones: impl IntoIterator<Item = (Point, StoneColor)>) -> Self {
        self.stones = stones.into_iter().collect();
        self
    }

    /// Sets the last played move coordinate.
    pub fn with_last_move(mut self, last_move: Option<Point>) -> Self {
        self.last_move = last_move;
        self
    }

    /// Sets the markers on the board.
    pub fn with_markers(mut self, markers: impl IntoIterator<Item = (Point, Marker)>) -> Self {
        self.markers = markers.into_iter().collect();
        self
    }

    /// Sets the freehand overlay shapes (lines, arrows).
    pub fn with_shapes(mut self, shapes: impl IntoIterator<Item = FreehandShape>) -> Self {
        self.shapes = shapes.into_iter().collect();
        self
    }

    /// Sets the AI candidate heatmap points.
    pub fn with_heatmap(mut self, heatmap: impl IntoIterator<Item = (Point, HeatmapPoint)>) -> Self {
        self.heatmap = heatmap.into_iter().collect();
        self
    }

    /// Sets the ghost / hover preview stone.
    pub fn with_ghost(mut self, ghost: Option<(Point, StoneColor)>) -> Self {
        self.ghost_stone = ghost;
        self
    }

    /// Finds the stone color placed at a given point, if any.
    pub fn stone_at(&self, point: Point) -> Option<StoneColor> {
        self.stones
            .iter()
            .find(|(p, _)| *p == point)
            .map(|(_, c)| *c)
    }

    /// Finds any marker placed at a given point, if any.
    pub fn marker_at(&self, point: Point) -> Option<&Marker> {
        self.markers
            .iter()
            .find(|(p, _)| *p == point)
            .map(|(_, m)| m)
    }
}

/// Canvas caching containers for high-performance rendering.
/// Holds static layer caches to avoid re-rendering unchanged board components.
#[derive(Debug, Default)]
pub struct BoardCache {
    /// Cached static board: wood background, grid lines, star points, and coordinate labels.
    pub grid_cache: Cache,
    /// Cached static placed stones.
    pub stones_cache: Cache,
}

impl BoardCache {
    /// Creates a new empty board cache.
    pub fn new() -> Self {
        Self {
            grid_cache: Cache::new(),
            stones_cache: Cache::new(),
        }
    }

    /// Clears all cached canvas layers, forcing a complete re-draw.
    pub fn clear(&mut self) {
        self.grid_cache.clear();
        self.stones_cache.clear();
    }

    /// Invalidates only the stones cache (useful when a stone is placed or captured).
    pub fn invalidate_stones(&mut self) {
        self.stones_cache.clear();
    }

    /// Invalidates the grid cache (useful when resizing or changing themes).
    pub fn invalidate_grid(&mut self) {
        self.grid_cache.clear();
    }
}
