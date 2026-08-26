use std::fmt;

/// The evaluation visualization mode of the chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartMode {
    /// Winrate percentage (0.0% to 100.0%, 50.0% central baseline, Black's perspective).
    #[default]
    Winrate,
    /// Estimated point score lead (positive = Black leads, negative = White leads, 0.0 baseline).
    ScoreLead,
}

impl ChartMode {
    pub fn is_winrate(&self) -> bool {
        matches!(self, Self::Winrate)
    }

    pub fn is_score_lead(&self) -> bool {
        matches!(self, Self::ScoreLead)
    }
}

/// A single evaluation data point along the game move timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartDataPoint {
    /// Move sequence number (0 = root / empty board, 1 = first move, etc.).
    pub move_number: usize,
    /// Winrate normalized between 0.0 and 1.0 from Black's perspective (e.g. 0.55 = 55% Black).
    pub winrate: f32,
    /// Estimated score lead in points from Black's perspective (e.g. +3.5 or -7.0).
    pub score_lead: f32,
    /// Optional associated GameTree node index.
    pub node_id: Option<usize>,
}

impl ChartDataPoint {
    /// Creates a new data point with normalized winrate (0.0 ..= 1.0) and score lead.
    pub fn new(move_number: usize, winrate: f32, score_lead: f32) -> Self {
        Self {
            move_number,
            winrate: winrate.clamp(0.0, 1.0),
            score_lead,
            node_id: None,
        }
    }

    /// Attaches a tree node ID to the data point.
    pub fn with_node_id(mut self, node_id: usize) -> Self {
        self.node_id = Some(node_id);
        self
    }

    /// Returns the winrate formatted as a percentage between 0.0% and 100.0%.
    #[inline]
    pub fn winrate_percentage(&self) -> f32 {
        self.winrate * 100.0
    }
}

/// Severity classification for game moves based on winrate loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MistakeSeverity {
    /// Minor inaccuracy (typically 5% - 10% winrate drop).
    Inaccuracy,
    /// Noticeable mistake (typically 10% - 20% winrate drop).
    Mistake,
    /// Critical blunder (typically > 20% winrate drop).
    Blunder,
}

impl fmt::Display for MistakeSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inaccuracy => write!(f, "Inaccuracy"),
            Self::Mistake => write!(f, "Mistake"),
            Self::Blunder => write!(f, "Blunder"),
        }
    }
}

/// Information about a detected mistake on a specific move.
#[derive(Debug, Clone, PartialEq)]
pub struct DetectedMistake {
    /// The move index where the mistake occurred.
    pub move_number: usize,
    /// Classification level of the error.
    pub severity: MistakeSeverity,
    /// The absolute winrate percentage drop (0.0 .. 1.0) suffered by the player who moved.
    pub winrate_loss: f32,
    /// Winrate before the move (from Black's perspective).
    pub prev_winrate: f32,
    /// Winrate after the move (from Black's perspective).
    pub new_winrate: f32,
}

/// Complete dataset container holding the sequence of evaluations.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartData {
    pub points: Vec<ChartDataPoint>,
}

impl ChartData {
    /// Creates a dataset from a vector of data points, ensuring points are sorted by move number.
    pub fn new(mut points: Vec<ChartDataPoint>) -> Self {
        points.sort_by_key(|p| p.move_number);
        Self { points }
    }

    /// Creates an empty dataset.
    pub fn empty() -> Self {
        Self { points: Vec::new() }
    }

    /// Number of evaluation points in the chart.
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Returns `true` if there are no evaluation points.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Gets the evaluation point at the given index.
    pub fn get(&self, index: usize) -> Option<&ChartDataPoint> {
        self.points.get(index)
    }

    /// Finds a data point with the exact `move_number`.
    pub fn find_by_move(&self, move_number: usize) -> Option<&ChartDataPoint> {
        self.points.iter().find(|p| p.move_number == move_number)
    }

    /// Returns the highest move number in the dataset (or 0 if empty).
    pub fn max_move_number(&self) -> usize {
        self.points.iter().map(|p| p.move_number).max().unwrap_or(0)
    }

    /// Calculates the minimum and maximum score lead across all points.
    /// Guarantees at least a minimal span of `[-5.0, 5.0]` around zero for clean rendering.
    pub fn min_max_score(&self) -> (f32, f32) {
        if self.points.is_empty() {
            return (-10.0, 10.0);
        }

        let mut min_val = 0.0f32;
        let mut max_val = 0.0f32;

        for p in &self.points {
            if p.score_lead < min_val {
                min_val = p.score_lead;
            }
            if p.score_lead > max_val {
                max_val = p.score_lead;
            }
        }

        // Guarantee a minimum visible range
        if max_val < 5.0 {
            max_val = 5.0;
        }
        if min_val > -5.0 {
            min_val = -5.0;
        }

        (min_val, max_val)
    }

    /// Detects inaccuracies, mistakes, and blunders along the timeline.
    ///
    /// Evaluates the winrate loss for the player who made the move at each step:
    /// - Black move (odd / move 1, 3, 5...): loss is `prev_winrate - new_winrate`.
    /// - White move (even / move 2, 4, 6...): loss is `new_winrate - prev_winrate`.
    ///
    /// Default standard thresholds:
    /// - Inaccuracy: >= 0.05 (5%)
    /// - Mistake: >= 0.10 (10%)
    /// - Blunder: >= 0.20 (20%)
    pub fn detect_mistakes(
        &self,
        inaccuracy_thresh: f32,
        mistake_thresh: f32,
        blunder_thresh: f32,
    ) -> Vec<DetectedMistake> {
        if self.points.len() < 2 {
            return Vec::new();
        }

        let mut mistakes = Vec::new();

        for i in 1..self.points.len() {
            let prev = &self.points[i - 1];
            let curr = &self.points[i];

            // In standard Go, odd moves are played by Black, even moves by White.
            let is_black_move = curr.move_number % 2 == 1;

            let winrate_loss = if is_black_move {
                prev.winrate - curr.winrate
            } else {
                curr.winrate - prev.winrate
            };

            let severity = if winrate_loss >= blunder_thresh {
                Some(MistakeSeverity::Blunder)
            } else if winrate_loss >= mistake_thresh {
                Some(MistakeSeverity::Mistake)
            } else if winrate_loss >= inaccuracy_thresh {
                Some(MistakeSeverity::Inaccuracy)
            } else {
                None
            };

            if let Some(severity) = severity {
                mistakes.push(DetectedMistake {
                    move_number: curr.move_number,
                    severity,
                    winrate_loss,
                    prev_winrate: prev.winrate,
                    new_winrate: curr.winrate,
                });
            }
        }

        mistakes
    }

    /// Extracts evaluation data directly from the active branch of a `GameTree` (from root to current node and down its variation line).
    #[cfg(feature = "libgo-core")]
    pub fn from_active_branch(tree: &libgo_core::tree::GameTree) -> Self {
        Self::from_node_branch(tree, tree.current)
    }

    /// Extracts evaluation data for the branch passing through `target_node`.
    #[cfg(feature = "libgo-core")]
    pub fn from_node_branch(
        tree: &libgo_core::tree::GameTree,
        target_node: libgo_core::tree::NodeId,
    ) -> Self {
        let mut path_nodes: Vec<libgo_core::tree::NodeId> = Vec::new();

        // 1. Collect path from root down to target_node
        let mut curr = Some(target_node);
        while let Some(id) = curr {
            path_nodes.push(id);
            curr = tree.get_node(id).and_then(|n| n.parent);
        }
        path_nodes.reverse();

        // 2. Continue following the primary line (first_child) from target_node down to the leaf of this variation
        let mut child_curr = tree.get_node(target_node).and_then(|n| n.first_child);
        while let Some(child_id) = child_curr {
            path_nodes.push(child_id);
            child_curr = tree.get_node(child_id).and_then(|n| n.first_child);
        }

        // 3. Build ChartDataPoints along the active branch
        let mut points = Vec::new();
        let mut move_num = 0;
        let mut last_known_wr = 0.5;
        let mut last_known_score = 0.0;

        for node_id in path_nodes {
            if let Some(node) = tree.get_node(node_id) {
                let is_move = node
                    .get_property(&libgo_core::tree::PropertyKey::B)
                    .is_some()
                    || node
                        .get_property(&libgo_core::tree::PropertyKey::W)
                        .is_some();

                if is_move {
                    move_num += 1;
                }

                let mut winrate = None;
                let mut score_lead = None;

                if let Some(wr_str) = node.get_property_str(&libgo_core::tree::PropertyKey::Winrate)
                    && let Ok(val) = wr_str.parse::<f32>()
                {
                    // WR_AI in SGF is always stored in 0.0..100.0 percentage format
                    winrate = Some((val / 100.0).clamp(0.0, 1.0));
                }

                if let Some(sb_str) =
                    node.get_property_str(&libgo_core::tree::PropertyKey::ScoreLead)
                    && let Ok(val) = sb_str.parse::<f32>()
                {
                    score_lead = Some(val);
                }

                if let Some(wr) = winrate {
                    last_known_wr = wr;
                }
                if let Some(sb) = score_lead {
                    last_known_score = sb;
                }

                points.push(ChartDataPoint {
                    move_number: move_num,
                    winrate: winrate.unwrap_or(last_known_wr),
                    score_lead: score_lead.unwrap_or(last_known_score),
                    node_id: Some(node_id.0),
                });
            }
        }

        Self::new(points)
    }

    /// Extracts evaluation data from the active branch of a `GameTree`.
    #[cfg(feature = "libgo-core")]
    pub fn from_game_tree(tree: &libgo_core::tree::GameTree) -> Self {
        Self::from_active_branch(tree)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "libgo-core")]
    #[test]
    fn test_chart_data_from_active_branch() {
        use libgo_core::tree::{GameTree, PropertyKey, PropertyValue};

        let mut tree = GameTree::new();
        // Root -> M1 -> M2 (Mainline)
        let m1 = tree.add_child(tree.root);
        tree.nodes[m1.0].set_property(PropertyKey::B, PropertyValue::Single("dd".to_string()));
        tree.nodes[m1.0].set_property(
            PropertyKey::Winrate,
            PropertyValue::Single("55.0".to_string()),
        );
        tree.nodes[m1.0].set_property(
            PropertyKey::ScoreLead,
            PropertyValue::Single("1.5".to_string()),
        );

        let m2 = tree.add_child(m1);
        tree.nodes[m2.0].set_property(PropertyKey::W, PropertyValue::Single("pd".to_string()));
        tree.nodes[m2.0].set_property(
            PropertyKey::Winrate,
            PropertyValue::Single("48.0".to_string()),
        );
        tree.nodes[m2.0].set_property(
            PropertyKey::ScoreLead,
            PropertyValue::Single("-0.5".to_string()),
        );

        // Branch from M1: Var1 -> Var2
        let v1 = tree.add_child(m1);
        tree.nodes[v1.0].set_property(PropertyKey::W, PropertyValue::Single("dp".to_string()));
        tree.nodes[v1.0].set_property(
            PropertyKey::Winrate,
            PropertyValue::Single("70.0".to_string()),
        );
        tree.nodes[v1.0].set_property(
            PropertyKey::ScoreLead,
            PropertyValue::Single("4.0".to_string()),
        );

        let v2 = tree.add_child(v1);
        tree.nodes[v2.0].set_property(PropertyKey::B, PropertyValue::Single("pp".to_string()));
        tree.nodes[v2.0].set_property(
            PropertyKey::Winrate,
            PropertyValue::Single("85.0".to_string()),
        );
        tree.nodes[v2.0].set_property(
            PropertyKey::ScoreLead,
            PropertyValue::Single("8.5".to_string()),
        );

        // 1. When current is root or on mainline (e.g. M2):
        tree.set_current(m2);
        let main_chart = ChartData::from_active_branch(&tree);
        assert_eq!(main_chart.len(), 3); // Root, M1, M2
        assert!((main_chart.find_by_move(1).unwrap().winrate - 0.55).abs() < 1e-4);
        assert!((main_chart.find_by_move(2).unwrap().winrate - 0.48).abs() < 1e-4);

        // 2. When current is on the variation branch (e.g. v1):
        tree.set_current(v1);
        let var_chart = ChartData::from_active_branch(&tree);
        assert_eq!(var_chart.len(), 4); // Root, M1, v1, v2
        assert_eq!(var_chart.find_by_move(1).unwrap().node_id, Some(m1.0));
        assert_eq!(var_chart.find_by_move(2).unwrap().node_id, Some(v1.0));
        assert!((var_chart.find_by_move(2).unwrap().winrate - 0.70).abs() < 1e-4);
        assert!((var_chart.find_by_move(3).unwrap().winrate - 0.85).abs() < 1e-4);
    }
}
