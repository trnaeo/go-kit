use crate::board::board::{Board, IllegalMoveError, MoveResult};
use crate::color::{Color, Move};
use crate::coord::Point;
use crate::rules::ruleset::RuleSet;
use crate::rules::scoring::{score_board, ScoreResult};
use crate::rules::validator::validate_move;
use crate::sgf::parser::{parse_sgf, SgfParseError};
use crate::sgf::serializer::serialize_sgf;
use crate::tree::arena::GameTree;
use crate::tree::node::{NodeId, PropertyKey, PropertyValue};

#[derive(Debug, Clone, PartialEq)]
pub struct Game<const N: usize, const WORDS: usize> {
    pub board: Board<N, WORDS>,
    pub tree: GameTree,
    pub ruleset: RuleSet,
    pub komi: f32,
    pub handicap: u32,
    pub history: Vec<u64>,
    pub consecutive_passes: u32,
    pub is_game_over: bool,
}

impl<const N: usize, const WORDS: usize> Game<N, WORDS> {
    pub fn new() -> Self {
        let ruleset = RuleSet::default();
        let komi = ruleset.default_komi();
        let board = Board::<N, WORDS>::default();
        let history = vec![board.zobrist_hash];

        let mut tree = GameTree::new();
        tree.root_mut().set_property(PropertyKey::SZ, PropertyValue::Single(N.to_string()));
        tree.root_mut().set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
        tree.root_mut().set_property(PropertyKey::RU, PropertyValue::Single(ruleset.to_string()));

        Self {
            board,
            tree,
            ruleset,
            komi,
            handicap: 0,
            history,
            consecutive_passes: 0,
            is_game_over: false,
        }
    }

    pub fn with_rules(ruleset: RuleSet, komi: f32) -> Self {
        let mut g = Self::new();
        g.ruleset = ruleset;
        g.komi = komi;
        g.tree.root_mut().set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
        g.tree.root_mut().set_property(PropertyKey::RU, PropertyValue::Single(ruleset.to_string()));
        g
    }

    /// Creates a `Game` instance initialized from an existing `GameTree`,
    /// synchronizing the board state to the end of the tree's main line.
    pub fn from_tree(tree: GameTree) -> Self {
        let mut game = Self::new();

        // Extract root properties if present
        let root = tree.root();
        if let Some(km) = root.get_property_str(&PropertyKey::KM).and_then(|s| s.parse::<f32>().ok()) {
            game.komi = km;
        }
        if let Some(ru_str) = root.get_property_str(&PropertyKey::RU) {
            game.ruleset = RuleSet::from_sgf_str(ru_str);
        }

        game.tree = tree;
        let last_mainline_node = game.tree.mainline().last().map(|n| n.id).unwrap_or(game.tree.root);
        game.navigate_to(last_mainline_node);

        game
    }

    /// Consumes the `Game` and returns the underlying `GameTree`.
    #[inline]
    pub fn into_tree(self) -> GameTree {
        self.tree
    }

    /// Returns an immutable reference to the `GameTree`.
    #[inline]
    pub fn tree(&self) -> &GameTree {
        &self.tree
    }

    /// Returns a mutable reference to the `GameTree`.
    #[inline]
    pub fn tree_mut(&mut self) -> &mut GameTree {
        &mut self.tree
    }

    /// Plays a move for the current player to move.
    pub fn play_move(&mut self, mv: Move) -> Result<MoveResult<WORDS>, IllegalMoveError> {
        if self.is_game_over {
            return Err(IllegalMoveError::GameOver);
        }

        // Validate using ruleset and Superko history
        validate_move(&self.board, mv, self.ruleset, &self.history)?;

        let current_color = self.board.turn;
        let result = self.board.play_move(mv)?;

        // Record in GameTree
        self.tree.play_move(current_color, mv, N);

        // Update history
        self.history.push(self.board.zobrist_hash);

        // Check consecutive passes
        if mv.is_pass() {
            self.consecutive_passes += 1;
            if self.consecutive_passes >= 2 {
                self.is_game_over = true;
            }
        } else {
            self.consecutive_passes = 0;
        }

        Ok(result)
    }

    pub fn pass(&mut self) -> Result<MoveResult<WORDS>, IllegalMoveError> {
        self.play_move(Move::Pass)
    }

    pub fn resign(&mut self, player: Color) {
        self.is_game_over = true;
        let winner = player.opponent();
        let res_str = format!("{winner}+R");
        self.tree.root_mut().set_property(PropertyKey::RE, PropertyValue::Single(res_str));
    }

    pub fn score(&self) -> ScoreResult<WORDS> {
        score_board(&self.board, self.ruleset, self.komi, None)
    }

    /// Rebuilds and syncs the board state to the given node in the GameTree.
    pub fn navigate_to(&mut self, target: NodeId) -> bool {
        if target.0 >= self.tree.len() {
            return false;
        }

        let path: Vec<NodeId> = self.tree.path_to(target).map(|n| n.id).collect();

        // Reset board
        let mut new_board = Board::<N, WORDS>::default();
        let mut new_history = vec![new_board.zobrist_hash];
        let mut passes = 0;

        // Apply setup stones at root if any (AB/AW)
        let root = self.tree.root();
        if let Some(ab) = root.get_property(&PropertyKey::AB) {
            for s in ab.as_list() {
                if let Ok(pt) = Point::from_sgf(s) {
                    let _ = new_board.add_stone(pt, Color::Black);
                }
            }
        }
        if let Some(aw) = root.get_property(&PropertyKey::AW) {
            for s in aw.as_list() {
                if let Ok(pt) = Point::from_sgf(s) {
                    let _ = new_board.add_stone(pt, Color::White);
                }
            }
        }

        // Replay moves and setup stones along path
        for &nid in path.iter().skip(1) {
            let node = match self.tree.get_node(nid) {
                Some(n) => n,
                None => break,
            };

            if let Some(ab) = node.get_property(&PropertyKey::AB) {
                for s in ab.as_list() {
                    if let Ok(pt) = Point::from_sgf(s) {
                        let _ = new_board.add_stone(pt, Color::Black);
                    }
                }
            }
            if let Some(aw) = node.get_property(&PropertyKey::AW) {
                for s in aw.as_list() {
                    if let Ok(pt) = Point::from_sgf(s) {
                        let _ = new_board.add_stone(pt, Color::White);
                    }
                }
            }
            if let Some(ae) = node.get_property(&PropertyKey::AE) {
                for s in ae.as_list() {
                    if let Ok(pt) = Point::from_sgf(s) {
                        let _ = new_board.remove_stone(pt);
                    }
                }
            }

            if let Some((color, mv)) = node.move_played(N) {
                new_board.turn = color;
                if new_board.play_move(mv).is_ok() {
                    new_history.push(new_board.zobrist_hash);
                    if mv.is_pass() {
                        passes += 1;
                    } else {
                        passes = 0;
                    }
                }
            }
        }

        self.board = new_board;
        self.history = new_history;
        self.consecutive_passes = passes;
        self.is_game_over = passes >= 2;
        self.tree.current = target;

        true
    }

    pub fn step_forward(&mut self) -> bool {
        if let Some(next_id) = self.tree.nodes[self.tree.current.0].first_child {
            self.navigate_to(next_id)
        } else {
            false
        }
    }

    pub fn step_backward(&mut self) -> bool {
        if let Some(parent_id) = self.tree.nodes[self.tree.current.0].parent {
            self.navigate_to(parent_id)
        } else {
            false
        }
    }

    pub fn to_sgf(&self) -> String {
        serialize_sgf(&self.tree)
    }

    pub fn from_sgf(sgf_str: &str) -> Result<Self, SgfParseError> {
        let tree = parse_sgf(sgf_str)?;
        Ok(Self::from_tree(tree))
    }
}

impl<const N: usize, const WORDS: usize> Default for Game<N, WORDS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize, const WORDS: usize> From<Game<N, WORDS>> for GameTree {
    fn from(game: Game<N, WORDS>) -> Self {
        game.into_tree()
    }
}

impl<const N: usize, const WORDS: usize> From<GameTree> for Game<N, WORDS> {
    fn from(tree: GameTree) -> Self {
        Self::from_tree(tree)
    }
}

// Standard game type aliases
pub type Game9 = Game<9, 2>;
pub type Game13 = Game<13, 3>;
pub type Game19 = Game<19, 6>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_tree_conversions() {
        let mut game = Game19::new();
        game.play_move(Move::Place(Point::new(3, 3))).unwrap();
        game.play_move(Move::Place(Point::new(15, 15))).unwrap();

        // Convert Game -> GameTree
        let tree: GameTree = game.into();
        assert_eq!(tree.len(), 3);

        // Convert GameTree -> Game
        let reconstructed: Game19 = tree.into();
        assert_eq!(reconstructed.board.black.count_ones(), 1);
        assert_eq!(reconstructed.board.white.count_ones(), 1);
        assert_eq!(reconstructed.tree.len(), 3);
    }

    #[test]
    fn test_game_play_and_navigation() {
        let mut game = Game19::new();
        game.play_move(Move::Place(Point::new(3, 3))).unwrap(); // B
        game.play_move(Move::Place(Point::new(15, 15))).unwrap(); // W
        game.play_move(Move::Place(Point::new(3, 15))).unwrap(); // B

        assert_eq!(game.board.black.count_ones(), 2);
        assert_eq!(game.board.white.count_ones(), 1);

        // Step back
        game.step_backward();
        assert_eq!(game.board.black.count_ones(), 1);
        assert_eq!(game.board.white.count_ones(), 1);

        // Step forward
        game.step_forward();
        assert_eq!(game.board.black.count_ones(), 2);
    }

    #[test]
    fn test_game_two_passes_end_game() {
        let mut game = Game9::new();
        assert!(!game.is_game_over);
        game.pass().unwrap();
        assert!(!game.is_game_over);
        game.pass().unwrap();
        assert!(game.is_game_over);

        // Move after game over should fail
        assert_eq!(
            game.play_move(Move::Place(Point::new(4, 4))),
            Err(IllegalMoveError::GameOver)
        );
    }
}
