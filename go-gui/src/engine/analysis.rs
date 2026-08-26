use std::collections::VecDeque;
use std::time::Instant;

use go_board_widget::{HeatmapPoint, Marker, Point, StoneColor};
use libgo_core::tree::{GameTree, NodeId, PropertyKey, PropertyValue};
use libgo_gtp::{AnalysisInfo, MoveAnalysis};

use crate::util::coord::gtp_to_widget;

/// Information about an in-flight asynchronous analysis request sent to a Go engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InFlightRequest {
    pub node_id: NodeId,
    pub color: StoneColor,
    pub timestamp: Instant,
}

/// The actively identified analysis target context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalysisContext {
    pub node_id: NodeId,
    pub analyzed_color: StoneColor,
}

/// Tracks asynchronous AI analysis requests and coordinates incoming streaming
/// responses from external GTP engines (like KataGo / Leela Zero).
///
/// # Responsibilities:
/// 1. Correlates streaming `AnalysisInfo` lines with the correct GameTree node.
/// 2. Handles streaming continuity when intermediate lines omit `rootInfo` / `currentPlayer`.
/// 3. Purges aborted requests when moves are played rapidly.
/// 4. Normalizes winrates and score leads consistently to Black's perspective (0.0 .. 1.0, + for Black).
/// 5. Safely writes normalized AI evaluation properties onto target GameTree nodes.
/// 6. Extracts board candidate move heatmaps and territory ownership markers.
#[derive(Debug, Clone)]
pub struct AnalysisTracker {
    queue: VecDeque<InFlightRequest>,
    last_context: Option<AnalysisContext>,
    latest_analysis: Option<AnalysisInfo>,
    max_queue_size: usize,
}

impl Default for AnalysisTracker {
    fn default() -> Self {
        Self::new(16)
    }
}

impl AnalysisTracker {
    /// Creates a new `AnalysisTracker` with the specified maximum in-flight queue capacity.
    pub fn new(max_queue_size: usize) -> Self {
        Self {
            queue: VecDeque::new(),
            last_context: None,
            latest_analysis: None,
            max_queue_size: max_queue_size.max(4),
        }
    }

    /// Registers a newly sent analysis request.
    pub fn register_request(&mut self, node_id: NodeId, color: StoneColor) {
        self.queue.push_back(InFlightRequest {
            node_id,
            color,
            timestamp: Instant::now(),
        });
        while self.queue.len() > self.max_queue_size {
            self.queue.pop_front();
        }
    }

    /// Correlates an incoming `AnalysisInfo` with the corresponding in-flight request
    /// or active streaming context.
    ///
    /// - If `info` contains `currentPlayer`, matches against the oldest request with that color
    ///   and drains any older obsolete requests that were aborted.
    /// - If `info` lacks `currentPlayer` (intermediate streaming packet), falls back to
    ///   `self.last_context` to maintain stream continuity.
    /// - Otherwise, falls back to the provided `fallback_node` and `fallback_color`.
    pub fn correlate_response(
        &mut self,
        info: &AnalysisInfo,
        fallback_node: NodeId,
        fallback_color: StoneColor,
    ) -> AnalysisContext {
        self.latest_analysis = Some(info.clone());

        if let Some(reported_color) = info.current_player() {
            let target_color = match reported_color {
                libgo_gtp::Color::Black => StoneColor::Black,
                libgo_gtp::Color::White => StoneColor::White,
            };

            if let Some(pos) = self.queue.iter().position(|req| req.color == target_color) {
                let in_flight = self.queue[pos];
                // Drain this request and any older aborted requests
                self.queue.drain(0..=pos);

                let context = AnalysisContext {
                    node_id: in_flight.node_id,
                    analyzed_color: in_flight.color,
                };
                self.last_context = Some(context);
                context
            } else {
                let context = AnalysisContext {
                    node_id: fallback_node,
                    analyzed_color: target_color,
                };
                self.last_context = Some(context);
                context
            }
        } else if let Some(context) = self.last_context {
            context
        } else {
            let context = AnalysisContext {
                node_id: fallback_node,
                analyzed_color: fallback_color,
            };
            self.last_context = Some(context);
            context
        }
    }

    /// Normalizes winrate and score lead to Black's perspective (0.0 ..= 1.0, + Black lead).
    ///
    /// - If analyzed for White (`kata-analyze W`): KataGo reports White's winrate $W_w$ and lead $S_w$,
    ///   so Black's winrate is $1.0 - W_w$ and Black's score lead is $-S_w$.
    /// - If analyzed for Black (`kata-analyze B`): KataGo reports Black's winrate $W_b$ and lead $S_b$,
    ///   so Black's winrate is $W_b$ and Black's score lead is $S_b$.
    pub fn normalize_perspective(
        best: &MoveAnalysis,
        analyzed_color: StoneColor,
    ) -> (f32, Option<f32>) {
        if analyzed_color == StoneColor::White {
            (
                (1.0 - best.winrate).clamp(0.0, 1.0),
                best.score_lead.map(|l| -l),
            )
        } else {
            (
                best.winrate.clamp(0.0, 1.0),
                best.score_lead,
            )
        }
    }

    /// Applies normalized AI evaluation metrics (`Winrate`, `Visits`, `ScoreLead`, `AI_ENGINE`)
    /// onto the target node in the GameTree.
    pub fn apply_to_node(
        &self,
        tree: &mut GameTree,
        target_node_id: NodeId,
        info: &AnalysisInfo,
        analyzed_color: StoneColor,
        engine_name: &str,
    ) -> bool {
        if let Some(best) = info.best_move() {
            let (wr_black, lead_black) = Self::normalize_perspective(best, analyzed_color);
            let winrate_pct = format!("{:.1}", wr_black * 100.0);
            let visits_str = best.visits.to_string();

            if let Some(target_node) = tree.get_node_mut(target_node_id) {
                target_node.set_property(PropertyKey::Winrate, PropertyValue::Single(winrate_pct));
                target_node.set_property(PropertyKey::Visits, PropertyValue::Single(visits_str));
                if let Some(lead) = lead_black {
                    target_node.set_property(PropertyKey::ScoreLead, PropertyValue::Single(format!("{lead:+.1}")));
                }
                target_node.set_property(
                    PropertyKey::Custom("AI_ENGINE".to_string()),
                    PropertyValue::Single(engine_name.to_string()),
                );
                return true;
            }
        }
        false
    }

    /// Extracts board candidate move heatmap points mapped to widget coordinates.
    pub fn extract_candidate_heatmap(info: &AnalysisInfo, board_size: usize) -> Vec<(Point, HeatmapPoint)> {
        let max_visits = info.moves.iter().map(|m| m.visits).max().unwrap_or(1) as f32;
        let mut heatmap = Vec::new();

        for m in &info.moves {
            if let Some(widget_pt) = gtp_to_widget(&m.move_vertex, board_size) {
                let ratio = if max_visits > 0.0 {
                    (m.visits as f32 / max_visits).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let mut pt = HeatmapPoint::new(m.winrate as f32, m.visits as u32, ratio);
                if let Some(lead) = m.score_lead {
                    pt = pt.with_score_lead(lead as f32);
                }
                heatmap.push((widget_pt, pt));
            }
        }

        heatmap
    }

    /// Extracts territory ownership markers from the analysis info for empty board points.
    pub fn extract_ownership_markers(
        info: &AnalysisInfo,
        board_size: usize,
        is_stone_present: impl Fn(Point) -> bool,
    ) -> Vec<(Point, Marker)> {
        let mut markers = Vec::new();
        if let Some(ownership) = info.ownership() {
            let sz = board_size;
            for y in 0..sz {
                for x in 0..sz {
                    let idx = y * sz + x;
                    if let Some(&val) = ownership.get(idx) {
                        let pt = Point::new(x as u8, (sz - 1 - y) as u8);
                        if !is_stone_present(pt) {
                            if val > 0.15 {
                                markers.push((pt, Marker::Territory(StoneColor::Black)));
                            } else if val < -0.15 {
                                markers.push((pt, Marker::Territory(StoneColor::White)));
                            }
                        }
                    }
                }
            }
        }
        markers
    }

    /// Returns a reference to the latest received `AnalysisInfo`, if any.
    pub fn latest_analysis(&self) -> Option<&AnalysisInfo> {
        self.latest_analysis.as_ref()
    }

    /// Returns the currently active streaming analysis context.
    #[allow(dead_code)]
    pub fn last_context(&self) -> Option<AnalysisContext> {
        self.last_context
    }

    /// Number of in-flight requests currently queued.
    #[allow(dead_code)]
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    /// Clears the in-flight request queue and streaming state (e.g. on new game, navigation, or engine stop).
    pub fn clear(&mut self) {
        self.queue.clear();
        self.last_context = None;
        self.latest_analysis = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libgo_gtp::{MoveAnalysis, RootAnalysisInfo, Vertex};

    fn mock_move(vertex: Vertex, visits: u64, winrate: f32, score_lead: Option<f32>) -> MoveAnalysis {
        MoveAnalysis {
            move_vertex: vertex,
            visits,
            winrate,
            score_lead,
            score_mean: None,
            score_stdev: None,
            prior: None,
            order: Some(0),
            utility: None,
            lcb: None,
            pv: Vec::new(),
            ownership: None,
        }
    }

    #[test]
    fn test_tracker_queue_and_correlation() {
        let mut tracker = AnalysisTracker::new(8);
        let node_b1 = NodeId(1);
        let node_w1 = NodeId(2);
        let node_b2 = NodeId(3);

        tracker.register_request(node_b1, StoneColor::Black);
        tracker.register_request(node_w1, StoneColor::White);
        tracker.register_request(node_b2, StoneColor::Black);

        assert_eq!(tracker.queue_len(), 3);

        // Analysis arrives for White (node_w1)
        let info_w = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('D', 4), 100, 0.90, Some(3.5))],
            root_info: Some(RootAnalysisInfo {
                visits: Some(100),
                winrate: Some(0.90),
                score_lead: Some(3.5),
                score_stdev: None,
                ownership: None,
                current_player: Some(libgo_gtp::Color::White),
            }),
            ownership: None,
        };

        let ctx = tracker.correlate_response(&info_w, NodeId(99), StoneColor::Black);
        assert_eq!(ctx.node_id, node_w1);
        assert_eq!(ctx.analyzed_color, StoneColor::White);
        // node_b1 and node_w1 were drained; only node_b2 remains in queue
        assert_eq!(tracker.queue_len(), 1);
    }

    #[test]
    fn test_tracker_streaming_continuity_without_rootinfo() {
        let mut tracker = AnalysisTracker::new(8);
        let node_1 = NodeId(10);
        tracker.register_request(node_1, StoneColor::Black);

        // 1. Initial response with rootInfo
        let info_with_root = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('Q', 16), 50, 0.60, Some(1.2))],
            root_info: Some(RootAnalysisInfo {
                visits: Some(50),
                winrate: Some(0.60),
                score_lead: Some(1.2),
                score_stdev: None,
                ownership: None,
                current_player: Some(libgo_gtp::Color::Black),
            }),
            ownership: None,
        };

        let ctx1 = tracker.correlate_response(&info_with_root, NodeId(99), StoneColor::White);
        assert_eq!(ctx1.node_id, node_1);
        assert_eq!(ctx1.analyzed_color, StoneColor::Black);

        // 2. Intermediate streaming packet with NO root_info
        let info_intermediate = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('Q', 16), 250, 0.65, Some(1.8))],
            root_info: None,
            ownership: None,
        };

        let ctx2 = tracker.correlate_response(&info_intermediate, NodeId(99), StoneColor::White);
        // Maintains continuity using last_context rather than taking the fallback
        assert_eq!(ctx2.node_id, node_1);
        assert_eq!(ctx2.analyzed_color, StoneColor::Black);
    }

    #[test]
    fn test_tracker_perspective_normalization() {
        let move_analysis = mock_move(Vertex::Point('D', 4), 500, 0.90, Some(4.0));

        // When analyzed for Black
        let (wr_b, lead_b) = AnalysisTracker::normalize_perspective(&move_analysis, StoneColor::Black);
        assert_eq!(wr_b, 0.90);
        assert_eq!(lead_b, Some(4.0));

        // When analyzed for White (White winning with 90%, +4.0 lead -> Black winrate is 10%, -4.0 lead)
        let (wr_w, lead_w) = AnalysisTracker::normalize_perspective(&move_analysis, StoneColor::White);
        assert!((wr_w - 0.10).abs() < 1e-5);
        assert_eq!(lead_w, Some(-4.0));
    }

    #[test]
    fn test_tracker_apply_to_game_tree() {
        let tracker = AnalysisTracker::new(8);
        let mut tree = GameTree::new();
        let root = tree.root;

        let info = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('K', 10), 1234, 0.75, Some(2.5))],
            root_info: None,
            ownership: None,
        };

        let success = tracker.apply_to_node(&mut tree, root, &info, StoneColor::Black, "KataGo Test");
        assert!(success);

        let root_node = tree.get_node(root).unwrap();
        assert_eq!(root_node.get_property_str(&PropertyKey::Winrate), Some("75.0"));
        assert_eq!(root_node.get_property_str(&PropertyKey::Visits), Some("1234"));
        assert_eq!(root_node.get_property_str(&PropertyKey::ScoreLead), Some("+2.5"));
        assert_eq!(
            root_node.get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string())),
            Some("KataGo Test")
        );
    }
}
