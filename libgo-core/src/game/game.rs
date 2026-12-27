use crate::board::board::{Board, IllegalMoveError, MoveResult};
use crate::color::{Color, Move};
use crate::coord::Point;
use crate::game::time::{ClockEvent, PlayerClock, TimeControl};
use crate::rules::ruleset::RuleSet;
use crate::rules::scoring::{ScoreResult, score_board};
use crate::rules::validator::validate_move;
use crate::sgf::parser::{SgfParseError, parse_sgf};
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
    pub time_control: TimeControl,
    pub clock_black: PlayerClock,
    pub clock_white: PlayerClock,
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
        let time_control = TimeControl::default();

        let mut tree = GameTree::new();
        tree.root_mut()
            .set_property(PropertyKey::SZ, PropertyValue::Single(N.to_string()));
        tree.root_mut()
            .set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
        tree.root_mut()
            .set_property(PropertyKey::RU, PropertyValue::Single(ruleset.to_string()));

        Self {
            board,
            tree,
            ruleset,
            komi,
            handicap: 0,
            time_control,
            clock_black: PlayerClock::new(time_control),
            clock_white: PlayerClock::new(time_control),
            history,
            consecutive_passes: 0,
            is_game_over: false,
        }
    }

    pub fn with_rules(ruleset: RuleSet, komi: f32) -> Self {
        let mut g = Self::new();
        g.ruleset = ruleset;
        g.komi = komi;
        g.tree
            .root_mut()
            .set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
        g.tree
            .root_mut()
            .set_property(PropertyKey::RU, PropertyValue::Single(ruleset.to_string()));
        g
    }

    pub fn with_time_control(mut self, time_control: TimeControl) -> Self {
        self.set_time_control(time_control);
        self
    }

    pub fn set_time_control(&mut self, time_control: TimeControl) {
        self.time_control = time_control;
        self.clock_black = PlayerClock::new(time_control);
        self.clock_white = PlayerClock::new(time_control);

        if let Some(tm) = time_control.to_sgf_tm() {
            self.tree
                .root_mut()
                .set_property(PropertyKey::TM, PropertyValue::Single(tm));
        }
        if let Some(ot) = time_control.to_sgf_ot() {
            self.tree
                .root_mut()
                .set_property(PropertyKey::OT, PropertyValue::Single(ot));
        }
    }

    /// Creates a `Game` instance initialized from an existing `GameTree`,
    /// synchronizing the board state to the end of the tree's main line.
    pub fn from_tree(tree: GameTree) -> Self {
        let mut game = Self::new();

        // Extract root properties if present
        let root = tree.root();
        if let Some(km) = root
            .get_property_str(&PropertyKey::KM)
            .and_then(|s| s.parse::<f32>().ok())
        {
            game.komi = km;
        }
        if let Some(ru_str) = root.get_property_str(&PropertyKey::RU) {
            game.ruleset = RuleSet::from_sgf_str(ru_str);
        }

        let tm_str = root.get_property_str(&PropertyKey::TM);
        let ot_str = root.get_property_str(&PropertyKey::OT);
        let tc = TimeControl::from_sgf(tm_str, ot_str);
        game.set_time_control(tc);

        game.tree = tree;
        let last_mainline_node = game
            .tree
            .mainline()
            .last()
            .map(|n| n.id)
            .unwrap_or(game.tree.root);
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

    /// Advances the clock of the active player to move.
    pub fn tick_clock(&mut self, delta_seconds: f32) -> Option<(Color, ClockEvent)> {
        if self.is_game_over {
            return None;
        }

        let turn = self.board.turn;
        let clock = match turn {
            Color::Black => &mut self.clock_black,
            Color::White => &mut self.clock_white,
        };

        if let Some(event) = clock.tick(delta_seconds) {
            if event == ClockEvent::Timeout {
                self.timeout(turn);
            }
            Some((turn, event))
        } else {
            None
        }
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
        let new_node_id = self.tree.play_move(current_color, mv, N);

        // Record SGF time stamps and update player clocks
        let (time_left, ot_count) = match current_color {
            Color::Black => {
                let was_running = self.clock_black.is_running;
                let data = self.clock_black.to_sgf_time_left();
                self.clock_black.register_move();
                if was_running {
                    self.clock_black.pause();
                    self.clock_white.start();
                }
                data
            }
            Color::White => {
                let was_running = self.clock_white.is_running;
                let data = self.clock_white.to_sgf_time_left();
                self.clock_white.register_move();
                if was_running {
                    self.clock_white.pause();
                    self.clock_black.start();
                }
                data
            }
        };

        if self.time_control != TimeControl::None {
            if let Some(node) = self.tree.get_node_mut(new_node_id) {
                match current_color {
                    Color::Black => {
                        node.set_property(
                            PropertyKey::BL,
                            PropertyValue::Single(format!("{:.1}", time_left)),
                        );
                        if let Some(ob) = ot_count {
                            node.set_property(
                                PropertyKey::OB,
                                PropertyValue::Single(ob.to_string()),
                            );
                        }
                    }
                    Color::White => {
                        node.set_property(
                            PropertyKey::WL,
                            PropertyValue::Single(format!("{:.1}", time_left)),
                        );
                        if let Some(ow) = ot_count {
                            node.set_property(
                                PropertyKey::OW,
                                PropertyValue::Single(ow.to_string()),
                            );
                        }
                    }
                }
            }
        }

        // Update history
        self.history.push(self.board.zobrist_hash);

        // Check consecutive passes
        if mv.is_pass() {
            self.consecutive_passes += 1;
            if self.consecutive_passes >= 2 {
                self.is_game_over = true;
                self.clock_black.pause();
                self.clock_white.pause();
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
        self.clock_black.pause();
        self.clock_white.pause();
        let winner = player.opponent().to_char();
        let res_str = format!("{winner}+R");
        self.tree
            .root_mut()
            .set_property(PropertyKey::RE, PropertyValue::Single(res_str));
    }

    pub fn timeout(&mut self, player: Color) {
        self.is_game_over = true;
        self.clock_black.pause();
        self.clock_white.pause();
        let winner = player.opponent().to_char();
        let res_str = format!("{winner}+T");
        self.tree
            .root_mut()
            .set_property(PropertyKey::RE, PropertyValue::Single(res_str));
    }

    pub fn score(&self) -> ScoreResult<WORDS> {
        score_board(&self.board, self.ruleset, self.komi, None)
    }

    /// Color to move in the starting position: White once handicap stones
    /// (`HA` >= 2 with `AB` setup stones on the root) are on the board, Black otherwise.
    fn initial_turn(&self) -> Color {
        let root = self.tree.root();
        let handicap = root
            .get_property_str(&PropertyKey::HA)
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0);
        let has_handicap_stones = root
            .get_property(&PropertyKey::AB)
            .is_some_and(|ab| !ab.as_list().is_empty());

        if handicap >= 2 && has_handicap_stones {
            Color::White
        } else {
            Color::Black
        }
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
        new_board.set_turn(self.initial_turn());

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
    fn test_handicap_game_white_moves_first() {
        let sgf = "(;SZ[19]HA[2]AB[pd][dp];W[dd];B[pp])";
        let mut game = Game19::from_sgf(sgf).unwrap();

        // Back at the starting position it is White's turn, not Black's
        let root = game.tree.root;
        game.navigate_to(root);
        assert_eq!(game.board.turn, Color::White);
        assert_eq!(game.board.zobrist_hash, game.board.compute_full_hash());

        game.step_forward();
        assert_eq!(game.board.turn, Color::Black);
        game.step_forward();
        assert_eq!(game.board.turn, Color::White);

        // Without handicap stones Black still starts
        let mut even = Game19::from_sgf("(;SZ[19];B[pd])").unwrap();
        let root = even.tree.root;
        even.navigate_to(root);
        assert_eq!(even.board.turn, Color::Black);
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

    #[test]
    fn test_game_time_control_and_sgf() {
        let tc = TimeControl::Japanese {
            main_time: 1800,
            periods: 5,
            period_time: 30,
        };
        let mut game = Game19::new().with_time_control(tc);
        game.clock_black.start();

        game.play_move(Move::Place(Point::new(3, 3))).unwrap(); // B
        assert!(game.clock_white.is_running);
        assert!(!game.clock_black.is_running);

        let sgf = game.to_sgf();
        assert!(sgf.contains("TM[1800]"));
        assert!(sgf.contains("OT[5x30 byo-yomi]"));
        assert!(sgf.contains("BL[1800.0]"));

        // Parse back
        let reloaded = Game19::from_sgf(&sgf).unwrap();
        assert_eq!(reloaded.time_control, tc);
    }

    #[test]
    fn test_game_timeout() {
        let tc = TimeControl::SuddenDeath { main_time: 5 };
        let mut game = Game9::new().with_time_control(tc);
        game.clock_black.start();

        // Black runs out of time
        let res = game.tick_clock(6.0);
        assert_eq!(res, Some((Color::Black, ClockEvent::Timeout)));
        assert!(game.is_game_over);
        assert_eq!(
            game.tree.root().get_property_str(&PropertyKey::RE),
            Some("W+T")
        );
    }
}
