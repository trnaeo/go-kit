use std::collections::VecDeque;
use std::time::Instant;

use go_board_widget::{HeatmapPoint, Marker, Point, StoneColor};
use libgo_core::tree::{GameTree, NodeId, PropertyKey, PropertyValue};
use libgo_gtp::{AnalysisInfo, MoveAnalysis};

use crate::util::coord::gtp_to_widget;

/// Information about an in-flight asynchronous analysis request sent to a Go engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InFlightRequest {
    /// GTP id the request was sent with; the engine repeats it when it starts answering.
    pub query_id: u32,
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

/// Task representing a single node in a batch analysis job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchTask {
    pub node_id: NodeId,
    pub color_to_analyze: StoneColor,
    pub target_visits: u64,
}

/// Progress state of an active batch analysis job.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BatchAnalysisProgress {
    pub current_step: usize,
    pub total_steps: usize,
    pub current_node: Option<NodeId>,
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
/// 7. Manages batch / full-game asynchronous evaluations across the GameTree.
#[derive(Debug, Clone)]
pub struct AnalysisTracker {
    queue: VecDeque<InFlightRequest>,
    last_context: Option<AnalysisContext>,
    latest_analysis: Option<AnalysisInfo>,
    max_queue_size: usize,
    // Batch analysis state
    batch_tasks: VecDeque<BatchTask>,
    batch_total: usize,
    batch_completed: usize,
    is_batch_active: bool,
    current_batch_task: Option<BatchTask>,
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
            batch_tasks: VecDeque::new(),
            batch_total: 0,
            batch_completed: 0,
            is_batch_active: false,
            current_batch_task: None,
        }
    }

    /// Registers a newly sent analysis request.
    pub fn register_request(&mut self, query_id: u32, node_id: NodeId, color: StoneColor) {
        self.queue.push_back(InFlightRequest {
            query_id,
            node_id,
            color,
            timestamp: Instant::now(),
        });
        while self.queue.len() > self.max_queue_size {
            self.queue.pop_front();
        }
    }

    /// The engine acknowledged the analysis request `query_id`: every packet from now on
    /// describes that request's position, seen from that request's color. Packets carry
    /// neither, so this acknowledgement is what ties a stream to its request.
    ///
    /// Returns `false` if `query_id` is not a pending analysis request.
    pub fn stream_started(&mut self, query_id: u32) -> bool {
        let Some(pos) = self.queue.iter().position(|req| req.query_id == query_id) else {
            return false;
        };
        let request = self.queue[pos];
        // Older requests were superseded before the engine got to them
        self.queue.drain(0..=pos);
        self.last_context = Some(AnalysisContext {
            node_id: request.node_id,
            analyzed_color: request.color,
        });
        // The previous packet belongs to the stream that just ended
        self.latest_analysis = None;
        true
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
            (best.winrate.clamp(0.0, 1.0), best.score_lead)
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
        let evaluation = if let Some(best) = info.best_move() {
            let (wr_black, lead_black) = Self::normalize_perspective(best, analyzed_color);
            Some((wr_black, lead_black, best.visits))
        } else if let Some(ref root) = info.root_info {
            if let Some(w) = root.winrate {
                let wr_black = if analyzed_color == StoneColor::Black {
                    w.clamp(0.0, 1.0)
                } else {
                    (1.0 - w).clamp(0.0, 1.0)
                };
                let lead_black = root.score_lead.map(|l| {
                    if analyzed_color == StoneColor::Black {
                        l
                    } else {
                        -l
                    }
                });
                Some((wr_black, lead_black, root.visits.unwrap_or(0)))
            } else {
                None
            }
        } else {
            None
        };

        if let Some((wr_black, lead_black, visits)) = evaluation {
            let winrate_pct = format!("{:.1}", wr_black * 100.0);
            let visits_str = visits.to_string();

            if let Some(target_node) = tree.get_node_mut(target_node_id) {
                target_node.set_property(PropertyKey::Winrate, PropertyValue::Single(winrate_pct));
                target_node.set_property(PropertyKey::Visits, PropertyValue::Single(visits_str));
                if let Some(lead) = lead_black {
                    target_node.set_property(
                        PropertyKey::ScoreLead,
                        PropertyValue::Single(format!("{lead:+.1}")),
                    );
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
    pub fn extract_candidate_heatmap(
        info: &AnalysisInfo,
        board_size: usize,
    ) -> Vec<(Point, HeatmapPoint)> {
        let max_visits = info.moves.iter().map(|m| m.visits).max().unwrap_or(1) as f32;
        let mut heatmap = Vec::new();

        for m in &info.moves {
            if let Some(widget_pt) = gtp_to_widget(&m.move_vertex, board_size) {
                let ratio = if max_visits > 0.0 {
                    (m.visits as f32 / max_visits).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let mut pt = HeatmapPoint::new(m.winrate, m.visits as u32, ratio);
                if let Some(lead) = m.score_lead {
                    pt = pt.with_score_lead(lead);
                }
                heatmap.push((widget_pt, pt));
            }
        }

        heatmap
    }

    /// Extracts territory ownership markers from the analysis info for empty board points.
    ///
    /// KataGo lists ownership row by row starting at the top-left corner (A19 on 19x19),
    /// which is also the origin of the board widget, and reports it from the point of view
    /// of `analyzed_color`: positive values belong to that color.
    pub fn extract_ownership_markers(
        info: &AnalysisInfo,
        board_size: usize,
        analyzed_color: StoneColor,
        is_stone_present: impl Fn(Point) -> bool,
    ) -> Vec<(Point, Marker)> {
        let mut markers = Vec::new();
        if let Some(ownership) = info.ownership() {
            let sz = board_size;
            for (idx, &val) in ownership.iter().enumerate().take(sz * sz) {
                let pt = Point::new((idx % sz) as u8, (idx / sz) as u8);
                let black_ownership = if analyzed_color == StoneColor::Black {
                    val
                } else {
                    -val
                };
                if !is_stone_present(pt) {
                    if black_ownership > 0.15 {
                        markers.push((pt, Marker::Territory(StoneColor::Black)));
                    } else if black_ownership < -0.15 {
                        markers.push((pt, Marker::Territory(StoneColor::White)));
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

    /// Returns the latest received `AnalysisInfo` together with the color it was analyzed for.
    pub fn latest_analysis_with_color(&self) -> Option<(&AnalysisInfo, StoneColor)> {
        self.latest_analysis
            .as_ref()
            .zip(self.last_context.map(|context| context.analyzed_color))
    }

    /// Returns the currently active streaming analysis context.
    #[allow(dead_code)]
    pub fn last_context(&self) -> Option<AnalysisContext> {
        self.last_context
    }

    /// Number of in-flight requests currently queued.
    #[allow(dead_code)]
    /// Commits the latest available analysis evaluation snapshot permanently onto the specified target node.
    pub fn commit_current_evaluation(
        &self,
        tree: &mut GameTree,
        target_node_id: NodeId,
        analyzed_color: StoneColor,
        engine_name: &str,
    ) -> bool {
        if let Some(ref info) = self.latest_analysis {
            self.apply_to_node(tree, target_node_id, info, analyzed_color, engine_name)
        } else {
            false
        }
    }

    /// Starts a batch analysis over the active branch in the GameTree.
    /// Populates the batch task queue with all nodes requiring analysis.
    pub fn start_batch_analysis(
        &mut self,
        tree: &GameTree,
        target_visits: u64,
    ) -> Option<BatchTask> {
        self.batch_tasks.clear();
        self.batch_completed = 0;

        // Collect all nodes from root down to current and along the mainline
        let mut path = Vec::new();
        let mut curr = Some(tree.root);
        while let Some(id) = curr {
            path.push(id);
            curr = tree.get_node(id).and_then(|n| n.first_child);
        }

        for &node_id in &path {
            if let Some(node) = tree.get_node(node_id) {
                // Determine the player color to analyze for this node
                let color_to_analyze = if let Some(_b) = node.get_property(&PropertyKey::B) {
                    StoneColor::White
                } else if let Some(_w) = node.get_property(&PropertyKey::W) {
                    StoneColor::Black
                } else {
                    StoneColor::Black
                };

                let needs_analysis = node.get_property(&PropertyKey::Winrate).is_none()
                    || node
                        .get_property_str(&PropertyKey::Visits)
                        .and_then(|v| v.parse::<u64>().ok())
                        .map(|v| v < target_visits)
                        .unwrap_or(true);

                if needs_analysis {
                    self.batch_tasks.push_back(BatchTask {
                        node_id,
                        color_to_analyze,
                        target_visits: target_visits.max(10),
                    });
                }
            }
        }

        self.batch_total = self.batch_tasks.len();
        self.is_batch_active = !self.batch_tasks.is_empty();
        self.current_batch_task = self.batch_tasks.pop_front();
        self.current_batch_task.clone()
    }

    /// Returns the currently processing batch task, if any.
    #[allow(dead_code)]
    pub fn current_batch_task(&self) -> Option<&BatchTask> {
        self.current_batch_task.as_ref()
    }

    /// Advances to the next batch task in the queue.
    pub fn next_batch_task(&mut self) -> Option<BatchTask> {
        self.current_batch_task = self.batch_tasks.pop_front();
        if self.current_batch_task.is_none() {
            self.is_batch_active = false;
        }
        self.current_batch_task.clone()
    }

    /// Processes an incoming analysis response during batch mode.
    /// Returns `(true, progress)` if the target node reached its target visits and finished, or `(false, progress)`.
    pub fn process_batch_response(
        &mut self,
        tree: &mut GameTree,
        info: &AnalysisInfo,
        engine_name: &str,
    ) -> (bool, BatchAnalysisProgress) {
        if let Some(ref task) = self.current_batch_task.clone() {
            let current_visits = info.best_move().map(|m| m.visits).unwrap_or(0);
            let root_visits = info.root_info.as_ref().and_then(|r| r.visits).unwrap_or(0);
            let visits = current_visits.max(root_visits);

            let is_finished = visits >= task.target_visits;

            // Apply evaluation to the task's node
            self.apply_to_node(tree, task.node_id, info, task.color_to_analyze, engine_name);

            if is_finished {
                self.batch_completed += 1;
            }

            let progress = BatchAnalysisProgress {
                current_step: self.batch_completed,
                total_steps: self.batch_total,
                current_node: Some(task.node_id),
            };

            (is_finished, progress)
        } else {
            (true, self.batch_progress())
        }
    }

    /// Returns current batch analysis progress.
    pub fn batch_progress(&self) -> BatchAnalysisProgress {
        BatchAnalysisProgress {
            current_step: self.batch_completed,
            total_steps: self.batch_total,
            current_node: self.current_batch_task.as_ref().map(|t| t.node_id),
        }
    }

    /// Whether batch analysis is currently active.
    pub fn is_batch_active(&self) -> bool {
        self.is_batch_active
    }

    /// Cancels any currently running batch analysis.
    pub fn cancel_batch_analysis(&mut self) {
        self.batch_tasks.clear();
        self.current_batch_task = None;
        self.is_batch_active = false;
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
        self.cancel_batch_analysis();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libgo_gtp::{MoveAnalysis, RootAnalysisInfo, Vertex};

    fn mock_move(
        vertex: Vertex,
        visits: u64,
        winrate: f32,
        score_lead: Option<f32>,
    ) -> MoveAnalysis {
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

        tracker.register_request(1, node_b1, StoneColor::Black);
        tracker.register_request(2, node_w1, StoneColor::White);
        tracker.register_request(3, node_b2, StoneColor::Black);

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
        tracker.register_request(1, node_1, StoneColor::Black);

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
    fn test_tracker_stream_follows_acknowledged_request() {
        let mut tracker = AnalysisTracker::new(8);
        let node_b = NodeId(1);
        let node_w = NodeId(2);
        // What KataGo actually streams: no rootInfo, hence no color and no position
        let packet = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('D', 4), 100, 0.60, Some(1.0))],
            root_info: None,
            ownership: None,
        };

        // The engine answers an id-tagged kata-analyze with a bare `=<id>`
        assert_eq!(
            libgo_gtp::parse_line("=7").ok(),
            Some(libgo_gtp::GtpResponse::Success {
                id: Some(7),
                text: String::new()
            })
        );

        tracker.register_request(7, node_b, StoneColor::Black);
        assert!(tracker.stream_started(7));
        let ctx = tracker.correlate_response(&packet, NodeId(99), StoneColor::White);
        assert_eq!(
            (ctx.node_id, ctx.analyzed_color),
            (node_b, StoneColor::Black)
        );

        // A move is played and the next position requested. Packets still in transit
        // belong to the old stream until the engine acknowledges the new request.
        tracker.register_request(8, node_w, StoneColor::White);
        let ctx = tracker.correlate_response(&packet, NodeId(99), StoneColor::White);
        assert_eq!(
            (ctx.node_id, ctx.analyzed_color),
            (node_b, StoneColor::Black)
        );

        assert!(tracker.stream_started(8));
        assert!(tracker.latest_analysis_with_color().is_none());
        let ctx = tracker.correlate_response(&packet, NodeId(99), StoneColor::Black);
        assert_eq!(
            (ctx.node_id, ctx.analyzed_color),
            (node_w, StoneColor::White)
        );
        assert_eq!(
            tracker.latest_analysis_with_color().map(|(_, color)| color),
            Some(StoneColor::White)
        );

        // Ids of other queries are not ours
        assert!(!tracker.stream_started(8));
        assert!(!tracker.stream_started(42));
    }

    #[test]
    fn test_ownership_markers_orientation_and_perspective() {
        // Top row of a 9x9 position as KataGo reported it when analyzing for Black:
        // A9 is Black's, C9 holds a white stone, D9 is neutral (seki), J9 is White's.
        let mut ownership = vec![0.0_f32; 81];
        ownership[0] = 1.0; // A9
        ownership[2] = -1.0; // C9
        ownership[3] = 0.06; // D9
        ownership[8] = -1.0; // J9
        ownership[80] = -1.0; // J1
        let white_stone = Point::new(2, 0);
        let expected = vec![
            (Point::new(0, 0), Marker::Territory(StoneColor::Black)),
            (Point::new(8, 0), Marker::Territory(StoneColor::White)),
            (Point::new(8, 8), Marker::Territory(StoneColor::White)),
        ];

        let for_black = AnalysisInfo {
            moves: Vec::new(),
            root_info: None,
            ownership: Some(ownership.clone()),
        };
        assert_eq!(
            AnalysisTracker::extract_ownership_markers(&for_black, 9, StoneColor::Black, |pt| pt
                == white_stone),
            expected
        );

        // The same position analyzed for White arrives with every sign flipped
        let for_white = AnalysisInfo {
            moves: Vec::new(),
            root_info: None,
            ownership: Some(ownership.iter().map(|v| -v).collect()),
        };
        assert_eq!(
            AnalysisTracker::extract_ownership_markers(&for_white, 9, StoneColor::White, |pt| pt
                == white_stone),
            expected
        );
    }

    #[test]
    fn test_tracker_perspective_normalization() {
        let move_analysis = mock_move(Vertex::Point('D', 4), 500, 0.90, Some(4.0));

        // When analyzed for Black
        let (wr_b, lead_b) =
            AnalysisTracker::normalize_perspective(&move_analysis, StoneColor::Black);
        assert_eq!(wr_b, 0.90);
        assert_eq!(lead_b, Some(4.0));

        // When analyzed for White (White winning with 90%, +4.0 lead -> Black winrate is 10%, -4.0 lead)
        let (wr_w, lead_w) =
            AnalysisTracker::normalize_perspective(&move_analysis, StoneColor::White);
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

        let success =
            tracker.apply_to_node(&mut tree, root, &info, StoneColor::Black, "KataGo Test");
        assert!(success);

        let root_node = tree.get_node(root).unwrap();
        assert_eq!(
            root_node.get_property_str(&PropertyKey::Winrate),
            Some("75.0")
        );
        assert_eq!(
            root_node.get_property_str(&PropertyKey::Visits),
            Some("1234")
        );
        assert_eq!(
            root_node.get_property_str(&PropertyKey::ScoreLead),
            Some("+2.5")
        );
        assert_eq!(
            root_node.get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string())),
            Some("KataGo Test")
        );
    }

    #[test]
    fn test_tracker_commit_current_evaluation() {
        let mut tracker = AnalysisTracker::new(8);
        let mut tree = GameTree::new();
        let root = tree.root;

        let info = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('D', 4), 50, 0.60, Some(1.0))],
            root_info: None,
            ownership: None,
        };

        // Correlate sets latest_analysis
        tracker.correlate_response(&info, root, StoneColor::Black);

        // Commit snapshot onto root
        let committed =
            tracker.commit_current_evaluation(&mut tree, root, StoneColor::Black, "KataGo Live");
        assert!(committed);

        let node = tree.get_node(root).unwrap();
        assert_eq!(node.get_property_str(&PropertyKey::Winrate), Some("60.0"));
        assert_eq!(node.get_property_str(&PropertyKey::Visits), Some("50"));
    }

    #[test]
    fn test_tracker_batch_lifecycle() {
        let mut tracker = AnalysisTracker::new(8);
        let mut tree = GameTree::new();
        let root = tree.root;

        // Add 2 child nodes
        let n1 = tree.add_child(root);
        tree.get_node_mut(n1)
            .unwrap()
            .set_property(PropertyKey::B, PropertyValue::Single("dp".to_string()));
        let n2 = tree.add_child(n1);
        tree.get_node_mut(n2)
            .unwrap()
            .set_property(PropertyKey::W, PropertyValue::Single("pd".to_string()));

        let task1 = tracker.start_batch_analysis(&tree, 100);
        assert!(task1.is_some());
        assert_eq!(task1.unwrap().node_id, root);
        assert!(tracker.is_batch_active());

        // Process response with 50 visits (not finished yet)
        let info_partial = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('D', 4), 50, 0.50, Some(0.0))],
            root_info: None,
            ownership: None,
        };
        let (finished, progress) =
            tracker.process_batch_response(&mut tree, &info_partial, "KataGo");
        assert!(!finished);
        assert_eq!(progress.current_step, 0);

        // Process response with 100 visits (finished task 1)
        let info_full = AnalysisInfo {
            moves: vec![mock_move(Vertex::Point('D', 4), 100, 0.52, Some(0.5))],
            root_info: None,
            ownership: None,
        };
        let (finished2, progress2) =
            tracker.process_batch_response(&mut tree, &info_full, "KataGo");
        assert!(finished2);
        assert_eq!(progress2.current_step, 1);

        // Advance to task 2
        let task2 = tracker.next_batch_task();
        assert!(task2.is_some());
        assert_eq!(task2.unwrap().node_id, n1);
    }
}
