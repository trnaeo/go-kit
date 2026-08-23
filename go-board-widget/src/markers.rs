use iced::Color;
use crate::types::{Point, StoneColor};

/// Visual marker / annotation drawn on an intersection or on top of a stone.
#[derive(Debug, Clone, PartialEq)]
pub enum Marker {
    /// Geometric circle marker.
    Circle,
    /// SGF standard equilateral triangle.
    Triangle,
    /// SGF standard square.
    Square,
    /// SGF standard cross ("X").
    Cross,
    /// Alphanumeric label / annotation text (e.g. "A", "B", "1", "12").
    Text(String),
    /// Territory marker (small square in Black or White territory).
    Territory(StoneColor),
    /// Last played move indicator (contrasting inner ring / dot).
    LastMove,
    /// Custom color circle or dot with radius scale.
    CustomDot { color: Color, radius_scale: f32 },
}

/// AI Heatmap / candidate move analysis data point.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatmapPoint {
    /// Estimated win rate for this move (0.0 to 1.0).
    pub winrate: f32,
    /// Estimated score lead in points (e.g. +3.5).
    pub score_lead: Option<f32>,
    /// Number of visits / playouts for this candidate.
    pub visits: u32,
    /// Relative playout ratio compared to best move (0.0 to 1.0).
    pub playout_ratio: f32,
    /// Optional custom text to display on the badge (e.g. "52.4%" or "+1.8").
    pub label: Option<String>,
}

impl HeatmapPoint {
    pub fn new(winrate: f32, visits: u32, playout_ratio: f32) -> Self {
        Self {
            winrate: winrate.clamp(0.0, 1.0),
            score_lead: None,
            visits,
            playout_ratio: playout_ratio.clamp(0.0, 1.0),
            label: None,
        }
    }

    pub fn with_score_lead(mut self, lead: f32) -> Self {
        self.score_lead = Some(lead);
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Freehand overlay shapes (lines, arrows, selection rectangles) connecting intersections.
#[derive(Debug, Clone, PartialEq)]
pub enum FreehandShape {
    /// Directed arrow from one point to another.
    Arrow {
        from: Point,
        to: Point,
        color: Option<Color>,
        width: Option<f32>,
    },
    /// Straight line between two points.
    Line {
        from: Point,
        to: Point,
        color: Option<Color>,
        width: Option<f32>,
    },
    /// Bounding rectangle selection over a region of the board.
    SelectionRect {
        from: Point,
        to: Point,
        color: Option<Color>,
    },
}
