use crate::ast::vertex::Vertex;

/// Real-time candidate move evaluation from modern AI engines (KataGo / Leela Zero).
#[derive(Debug, Clone, PartialEq)]
pub struct MoveAnalysis {
    /// The candidate move being evaluated.
    pub move_vertex: Vertex,
    /// Number of MCTS visits / simulations invested in this move.
    pub visits: u64,
    /// Predicted winrate for the current player, normalized as a float between 0.0 and 1.0 (e.g. 0.542 for 54.2%).
    pub winrate: f32,
    /// Estimated point lead/deficit (positive = current player leads, negative = trails).
    pub score_lead: Option<f32>,
    /// Estimated mean score.
    pub score_mean: Option<f32>,
    /// Standard deviation of the estimated score.
    pub score_stdev: Option<f32>,
    /// Prior probability from the policy network (0.0 .. 1.0).
    pub prior: Option<f32>,
    /// Rank order among candidate moves (0 = top move, 1 = second, etc.).
    pub order: Option<u32>,
    /// Utility value combining winrate and score.
    pub utility: Option<f32>,
    /// Lower confidence bound (LCB) of the winrate.
    pub lcb: Option<f32>,
    /// Principal Variation: the sequence of anticipated best continuation moves.
    pub pv: Vec<Vertex>,
    /// Optional territory ownership estimations if attached to this move.
    pub ownership: Option<Vec<f32>>,
}

impl MoveAnalysis {
    /// Returns the winrate as a percentage between 0.0% and 100.0%.
    #[inline]
    pub fn winrate_percentage(&self) -> f32 {
        self.winrate * 100.0
    }
}

/// Root-level board evaluation metadata (if provided by KataGo).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RootAnalysisInfo {
    pub visits: Option<u64>,
    pub winrate: Option<f32>,
    pub score_lead: Option<f32>,
    pub score_stdev: Option<f32>,
    /// Territory ownership estimation values (-1.0 to 1.0) for each intersection.
    pub ownership: Option<Vec<f32>>,
    /// Current player color being analyzed (if reported by KataGo).
    pub current_player: Option<crate::ast::color::Color>,
}

/// Full analysis container representing one analysis update frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnalysisInfo {
    /// Evaluated candidate moves, typically sorted by order / visits.
    pub moves: Vec<MoveAnalysis>,
    /// Root position summary info if present.
    pub root_info: Option<RootAnalysisInfo>,
    /// Optional territory ownership estimations (-1.0 to 1.0 for each intersection).
    pub ownership: Option<Vec<f32>>,
}

impl AnalysisInfo {
    /// Returns the player color being analyzed, if reported in root_info.
    #[inline]
    pub fn current_player(&self) -> Option<crate::ast::color::Color> {
        self.root_info.as_ref().and_then(|r| r.current_player)
    }

    /// Returns the best move according to the engine (order 0 or first move).
    pub fn best_move(&self) -> Option<&MoveAnalysis> {
        self.moves.iter().find(|m| m.order == Some(0)).or_else(|| self.moves.first())
    }

    /// Returns territory ownership estimates if provided by KataGo.
    pub fn ownership(&self) -> Option<&[f32]> {
        if let Some(ref own) = self.ownership {
            return Some(own.as_slice());
        }
        if let Some(ref root) = self.root_info {
            if let Some(ref own) = root.ownership {
                return Some(own.as_slice());
            }
        }
        for m in &self.moves {
            if let Some(ref own) = m.ownership {
                return Some(own.as_slice());
            }
        }
        None
    }
}
