use crate::bitboard::bitboard::BitBoard;
use crate::bitboard::masks::BoardMasks;
use crate::board::chain::{chain_liberties, find_captured_stones, find_chain};
use crate::board::zobrist::ZOBRIST;
use crate::color::{Color, Move};
use crate::coord::{CoordError, Point};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IllegalMoveError {
    OutOfBounds(Point),
    PointOccupied(Point),
    KoViolation(Point),
    Suicide(Point),
    GameOver,
}

impl fmt::Display for IllegalMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds(pt) => write!(f, "Point {pt} is out of bounds"),
            Self::PointOccupied(pt) => write!(f, "Point {pt} is already occupied"),
            Self::KoViolation(pt) => write!(f, "Illegal move at {pt} due to Ko rule"),
            Self::Suicide(pt) => write!(f, "Illegal suicide move at {pt}"),
            Self::GameOver => write!(f, "Game is already over"),
        }
    }
}

impl std::error::Error for IllegalMoveError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveResult<const WORDS: usize> {
    pub placed_point: Option<Point>,
    pub captured_stones: BitBoard<WORDS>,
    pub captured_count: u32,
    pub new_ko_point: Option<Point>,
}

/// Core Board representation using const generics.
/// `N`: Grid dimension (e.g. 9, 13, 19).
/// `WORDS`: Number of `u64` words to hold `N * N` bits.
#[derive(Clone, PartialEq, Eq)]
pub struct Board<const N: usize, const WORDS: usize> {
    pub black: BitBoard<WORDS>,
    pub white: BitBoard<WORDS>,
    pub turn: Color,
    pub prisoners_black: u32, // Captured White stones
    pub prisoners_white: u32, // Captured Black stones
    pub zobrist_hash: u64,
    pub ko_point: Option<Point>,
    pub masks: BoardMasks<N, WORDS>,
}

impl<const N: usize, const WORDS: usize> Board<N, WORDS> {
    pub const fn new() -> Self {
        let masks = BoardMasks::new();
        Self {
            black: BitBoard::new(),
            white: BitBoard::new(),
            turn: Color::Black,
            prisoners_black: 0,
            prisoners_white: 0,
            zobrist_hash: 0,
            ko_point: None,
            masks,
        }
    }

    #[inline]
    pub const fn size(&self) -> usize {
        N
    }

    #[inline]
    pub fn stones(&self, color: Color) -> BitBoard<WORDS> {
        match color {
            Color::Black => self.black,
            Color::White => self.white,
        }
    }

    #[inline]
    pub fn stones_mut(&mut self, color: Color) -> &mut BitBoard<WORDS> {
        match color {
            Color::Black => &mut self.black,
            Color::White => &mut self.white,
        }
    }

    #[inline]
    pub fn occupied(&self) -> BitBoard<WORDS> {
        self.black | self.white
    }

    #[inline]
    pub fn empty(&self) -> BitBoard<WORDS> {
        !(self.black | self.white) & self.masks.full_board
    }

    #[inline]
    pub fn color_at(&self, pt: Point) -> Option<Color> {
        if !pt.is_valid(N) {
            return None;
        }
        self.color_at_index(pt.to_index(N))
    }

    #[inline]
    pub fn color_at_index(&self, idx: usize) -> Option<Color> {
        if self.black.get_bit(idx) {
            Some(Color::Black)
        } else if self.white.get_bit(idx) {
            Some(Color::White)
        } else {
            None
        }
    }

    #[inline]
    pub fn is_empty_at(&self, pt: Point) -> bool {
        if !pt.is_valid(N) {
            return false;
        }
        let idx = pt.to_index(N);
        !self.black.get_bit(idx) && !self.white.get_bit(idx)
    }

    /// Computes the complete Zobrist hash from current state from scratch.
    pub fn compute_full_hash(&self) -> u64 {
        let mut hash = 0u64;
        for idx in self.black.iter_indices() {
            hash ^= ZOBRIST.stone_hash(Color::Black, idx);
        }
        for idx in self.white.iter_indices() {
            hash ^= ZOBRIST.stone_hash(Color::White, idx);
        }
        if self.turn == Color::Black {
            hash ^= ZOBRIST.turn_hash();
        }
        if let Some(ko) = self.ko_point {
            hash ^= ZOBRIST.ko_hash(ko.to_index(N));
        }
        hash
    }

    /// Checks if a move is legal under standard Go rules (vacancy, suicide prohibition, simple Ko).
    pub fn check_move_legality(&self, mv: Move) -> Result<(), IllegalMoveError> {
        match mv {
            Move::Pass | Move::Resign => Ok(()),
            Move::Place(pt) => {
                if !pt.is_valid(N) {
                    return Err(IllegalMoveError::OutOfBounds(pt));
                }
                let idx = pt.to_index(N);
                if self.occupied().get_bit(idx) {
                    return Err(IllegalMoveError::PointOccupied(pt));
                }

                // Check Simple Ko
                if self.ko_point == Some(pt) {
                    return Err(IllegalMoveError::KoViolation(pt));
                }

                // Simulate placement and verify suicide rule
                let mut temp_my = self.stones(self.turn);
                let temp_opp = self.stones(self.turn.opponent());
                temp_my.set_bit(idx);

                let empty_after = !(temp_my | temp_opp) & self.masks.full_board;
                let captured = find_captured_stones(idx, temp_opp, empty_after, &self.masks);

                if captured.is_not_empty() {
                    // If captures occur, the move is never a suicide
                    return Ok(());
                }

                // If no opponent stones captured, check if own chain has liberties
                let own_chain = find_chain(idx, temp_my, &self.masks);
                let own_libs = chain_liberties(own_chain, empty_after, &self.masks);
                if own_libs.is_empty() {
                    return Err(IllegalMoveError::Suicide(pt));
                }

                Ok(())
            }
        }
    }

    #[inline]
    pub fn is_legal(&self, mv: Move) -> bool {
        self.check_move_legality(mv).is_ok()
    }

    /// Plays a move on the board, updating stones, captures, hash, Ko point and turn.
    pub fn play_move(&mut self, mv: Move) -> Result<MoveResult<WORDS>, IllegalMoveError> {
        self.check_move_legality(mv)?;

        match mv {
            Move::Pass => {
                // Clear Ko point
                if let Some(ko) = self.ko_point.take() {
                    self.zobrist_hash ^= ZOBRIST.ko_hash(ko.to_index(N));
                }
                // Toggle turn and hash
                self.turn = self.turn.opponent();
                self.zobrist_hash ^= ZOBRIST.turn_hash();

                Ok(MoveResult {
                    placed_point: None,
                    captured_stones: BitBoard::EMPTY,
                    captured_count: 0,
                    new_ko_point: None,
                })
            }
            Move::Resign => {
                // Resign doesn't alter stones
                Ok(MoveResult {
                    placed_point: None,
                    captured_stones: BitBoard::EMPTY,
                    captured_count: 0,
                    new_ko_point: None,
                })
            }
            Move::Place(pt) => {
                let idx = pt.to_index(N);
                let current_turn = self.turn;
                let opp_turn = current_turn.opponent();

                // Clear existing ko hash if any
                if let Some(ko) = self.ko_point.take() {
                    self.zobrist_hash ^= ZOBRIST.ko_hash(ko.to_index(N));
                }

                // Place stone
                self.stones_mut(current_turn).set_bit(idx);
                self.zobrist_hash ^= ZOBRIST.stone_hash(current_turn, idx);

                // Find and remove captured opponent stones
                let empty_after = self.empty();
                let captured =
                    find_captured_stones(idx, self.stones(opp_turn), empty_after, &self.masks);

                let cap_count = captured.count_ones();
                if cap_count > 0 {
                    // Remove captured stones
                    *self.stones_mut(opp_turn) -= captured;
                    for cap_idx in captured.iter_indices() {
                        self.zobrist_hash ^= ZOBRIST.stone_hash(opp_turn, cap_idx);
                    }

                    match current_turn {
                        Color::Black => self.prisoners_black += cap_count,
                        Color::White => self.prisoners_white += cap_count,
                    }
                }

                // Check for new Ko condition:
                // If exactly 1 stone was captured, and the placed stone's chain has size 1 and exactly 1 liberty.
                let mut new_ko_point = None;
                if cap_count == 1 {
                    let own_chain = find_chain(idx, self.stones(current_turn), &self.masks);
                    if own_chain.count_ones() == 1 {
                        let own_libs = chain_liberties(own_chain, self.empty(), &self.masks);
                        if own_libs.count_ones() == 1 {
                            // The single captured stone index is the Ko point
                            if let Some(single_cap_idx) = captured.iter_indices().next() {
                                let ko = Point {
                                    x: (single_cap_idx % N) as u8,
                                    y: (single_cap_idx / N) as u8,
                                };
                                new_ko_point = Some(ko);
                                self.ko_point = Some(ko);
                                self.zobrist_hash ^= ZOBRIST.ko_hash(single_cap_idx);
                            }
                        }
                    }
                }

                // Toggle turn and turn hash
                self.turn = opp_turn;
                self.zobrist_hash ^= ZOBRIST.turn_hash();

                Ok(MoveResult {
                    placed_point: Some(pt),
                    captured_stones: captured,
                    captured_count: cap_count,
                    new_ko_point,
                })
            }
        }
    }

    /// Adds a stone to the board without rule checking (useful for handicap, setup, SGF AB/AW).
    pub fn add_stone(&mut self, pt: Point, color: Color) -> Result<(), CoordError> {
        if !pt.is_valid(N) {
            return Err(CoordError::OutOfBounds {
                x: pt.x,
                y: pt.y,
                size: N,
            });
        }
        let idx = pt.to_index(N);
        self.remove_stone(pt);
        self.stones_mut(color).set_bit(idx);
        self.zobrist_hash ^= ZOBRIST.stone_hash(color, idx);
        Ok(())
    }

    /// Removes a stone from the board if present.
    pub fn remove_stone(&mut self, pt: Point) -> Option<Color> {
        if !pt.is_valid(N) {
            return None;
        }
        let idx = pt.to_index(N);
        if self.black.get_bit(idx) {
            self.black.clear_bit(idx);
            self.zobrist_hash ^= ZOBRIST.stone_hash(Color::Black, idx);
            Some(Color::Black)
        } else if self.white.get_bit(idx) {
            self.white.clear_bit(idx);
            self.zobrist_hash ^= ZOBRIST.stone_hash(Color::White, idx);
            Some(Color::White)
        } else {
            None
        }
    }

    /// Sets the player to move, keeping the Zobrist hash in sync.
    pub fn set_turn(&mut self, color: Color) {
        if self.turn != color {
            self.turn = color;
            self.zobrist_hash ^= ZOBRIST.turn_hash();
        }
    }

    /// Resets the board to the initial empty state.
    pub fn clear(&mut self) {
        self.black = BitBoard::new();
        self.white = BitBoard::new();
        self.turn = Color::Black;
        self.prisoners_black = 0;
        self.prisoners_white = 0;
        self.zobrist_hash = ZOBRIST.turn_hash();
        self.ko_point = None;
    }
}

impl<const N: usize, const WORDS: usize> Default for Board<N, WORDS> {
    fn default() -> Self {
        let mut b = Self::new();
        b.zobrist_hash = b.compute_full_hash();
        b
    }
}

impl<const N: usize, const WORDS: usize> fmt::Debug for Board<N, WORDS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Board {}x{} (Turn: {:?}):", N, N, self.turn)?;
        for y in 0..N {
            for x in 0..N {
                let pt = Point::new(x as u8, y as u8);
                let c = match self.color_at(pt) {
                    Some(Color::Black) => 'X',
                    Some(Color::White) => 'O',
                    None => '.',
                };
                write!(f, "{c} ")?;
            }
            writeln!(f)?;
        }
        writeln!(
            f,
            "Prisoners: Black={}, White={}",
            self.prisoners_black, self.prisoners_white
        )?;
        if let Some(ko) = self.ko_point {
            writeln!(f, "Ko point: {ko}")?;
        }
        Ok(())
    }
}

// Standard board type aliases
pub type Board9 = Board<9, 2>;
pub type Board13 = Board<13, 3>;
pub type Board19 = Board<19, 6>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_board_initial_state() {
        let board = Board9::default();
        assert_eq!(board.turn, Color::Black);
        assert_eq!(board.prisoners_black, 0);
        assert_eq!(board.prisoners_white, 0);
        assert!(board.occupied().is_empty());
        assert_eq!(board.zobrist_hash, board.compute_full_hash());
    }

    #[test]
    fn test_board_capture_and_ko() {
        let mut board = Board9::default();
        // Setup a simple Ko situation:
        // Black at (1, 0), (0, 1), (1, 2)
        // White at (2, 0), (3, 1), (2, 2)
        // Black plays (2, 1), then White plays at (1, 1), capturing (2, 1)

        board.play_move(Move::Place(Point::new(1, 0))).unwrap(); // B
        board.play_move(Move::Place(Point::new(2, 0))).unwrap(); // W
        board.play_move(Move::Place(Point::new(0, 1))).unwrap(); // B
        board.play_move(Move::Place(Point::new(3, 1))).unwrap(); // W
        board.play_move(Move::Place(Point::new(1, 2))).unwrap(); // B
        board.play_move(Move::Place(Point::new(2, 2))).unwrap(); // W
        board.play_move(Move::Place(Point::new(2, 1))).unwrap(); // B (in atari)

        // White captures (2, 1) by playing (1, 1)
        let res = board.play_move(Move::Place(Point::new(1, 1))).unwrap();
        assert_eq!(res.captured_count, 1);
        assert_eq!(board.prisoners_white, 1);
        assert_eq!(board.ko_point, Some(Point::new(2, 1)));

        // Black immediately trying to recapture at (2, 1) should be forbidden by Ko rule
        let illegal_ko = board.play_move(Move::Place(Point::new(2, 1)));
        assert_eq!(
            illegal_ko,
            Err(IllegalMoveError::KoViolation(Point::new(2, 1)))
        );

        // Black passes, now white plays elsewhere, then black can play at (2, 1)
        board.play_move(Move::Pass).unwrap();
        board.play_move(Move::Place(Point::new(8, 8))).unwrap();
        assert!(board.is_legal(Move::Place(Point::new(2, 1))));
    }

    #[test]
    fn test_suicide_rule() {
        let mut board = Board9::default();
        // White surrounds (0, 0)
        board.add_stone(Point::new(1, 0), Color::White).unwrap();
        board.add_stone(Point::new(0, 1), Color::White).unwrap();

        // Black playing at (0, 0) is suicide
        assert_eq!(
            board.check_move_legality(Move::Place(Point::new(0, 0))),
            Err(IllegalMoveError::Suicide(Point::new(0, 0)))
        );
    }
}
