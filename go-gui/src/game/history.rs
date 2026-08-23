use go_board_widget::StoneColor;
use libgo_core::coord::Point as CorePoint;
use libgo_core::tree::{GameTree, NodeId, PropertyKey};

use crate::util::coord::{core_to_widget, format_gtp_coord};

/// A single step entry in the linear move history of a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveHistoryEntry {
    /// Move sequence number (1-indexed).
    pub move_number: usize,
    /// Associated `NodeId` in the `GameTree`.
    pub node_id: NodeId,
    /// Color of the player who made the move.
    pub color: StoneColor,
    /// Formatted move text (e.g. "D4", "Pass", "Resign", "Setup").
    pub move_text: String,
    /// Whether this entry is currently the active node on the board.
    pub is_active: bool,
}

/// Generates the linear move history list along the path from root to current node (or mainline).
pub fn build_move_history(tree: &GameTree, board_size: usize) -> Vec<MoveHistoryEntry> {
    let current_id = tree.current;
    let path: Vec<&libgo_core::tree::Node> = tree.path_to(current_id).collect();

    let mut entries = Vec::new();
    let mut move_num = 0;

    for node in path {
        if node.id == tree.root {
            continue; // Skip root node unless it's the only one
        }

        let color;
        let move_text;

        if let Some(mv_b) = node.get_property_str(&PropertyKey::B) {
            color = StoneColor::Black;
            move_text = format_sgf_move(mv_b, board_size);
            move_num += 1;
        } else if let Some(mv_w) = node.get_property_str(&PropertyKey::W) {
            color = StoneColor::White;
            move_text = format_sgf_move(mv_w, board_size);
            move_num += 1;
        } else if node.get_property(&PropertyKey::AB).is_some() || node.get_property(&PropertyKey::AW).is_some() {
            color = StoneColor::Black;
            move_text = "Setup".to_string();
            move_num += 1;
        } else {
            continue;
        }

        entries.push(MoveHistoryEntry {
            move_number: move_num,
            node_id: node.id,
            color,
            move_text,
            is_active: node.id == current_id,
        });
    }

    entries
}

fn format_sgf_move(sgf_str: &str, board_size: usize) -> String {
    if sgf_str.is_empty() || sgf_str == "tt" && board_size <= 19 {
        "Pass".to_string()
    } else if let Ok(core_pt) = CorePoint::from_sgf(sgf_str) {
        format_gtp_coord(core_to_widget(core_pt), board_size)
    } else {
        sgf_str.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libgo_core::rules::RuleSet;
    use crate::game::ActiveGame;
    use go_board_widget::Point as WidgetPoint;

    #[test]
    fn test_move_history_generation() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        let history_empty = build_move_history(game.tree(), 19);
        assert!(history_empty.is_empty());

        game.play_at(WidgetPoint::new(3, 15)).unwrap(); // D4
        game.play_at(WidgetPoint::new(15, 3)).unwrap(); // Q16

        let history = build_move_history(game.tree(), 19);
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].move_number, 1);
        assert_eq!(history[0].color, StoneColor::Black);
        assert_eq!(history[0].move_text, "D4");
        assert!(!history[0].is_active);

        assert_eq!(history[1].move_number, 2);
        assert_eq!(history[1].color, StoneColor::White);
        assert_eq!(history[1].move_text, "Q16");
        assert!(history[1].is_active);
    }
}
