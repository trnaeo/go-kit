//! # libgo-core
//!
//! A zero-allocation, const-generic Go (Baduk / Weiqi) core engine library in Rust.
//!
//! Features:
//! - **Bitboard Physical Layer:** Const generic board representation (`Board<N, WORDS>`, `Board9`, `Board13`, `Board19`)
//!   with zero dynamic heap allocations, bitwise edge masking, fast chain flood-fills and liberty counting.
//! - **Zobrist Hashing:** Fast $O(1)$ XOR updates for board states, turn, and Ko points.
//! - **Rules Engine:** Captures, suicide prohibition, simple Ko, Positional / Situational Superko, and Japanese / Chinese scoring.
//! - **Arena GameTree:** Contiguous memory AST for game trees and variations with $O(1)$ variation addition and promotion.
//! - **SGF FF[4] Support:** Robust parsing and serialization of SGF trees, variations, and properties.

pub mod bitboard;
pub mod board;
pub mod color;
pub mod coord;
pub mod game;
pub mod rules;
pub mod sgf;
pub mod tree;

// Public re-exports
pub use bitboard::{BitBoard, BoardMasks};
pub use board::{
    chain_liberties, count_chain_liberties, find_captured_stones, find_chain, Board, Board13,
    Board19, Board9, IllegalMoveError, MoveResult, ZobristTable, ZOBRIST,
};
pub use color::{Color, Move};
pub use coord::{CoordError, Point};
pub use game::{
    ClockEvent, ClockPhase, Game, Game13, Game19, Game9, PlayerClock, TimeControl,
};
pub use rules::{score_board, KoRule, RuleSet, ScoreResult, ScoringMethod};
pub use sgf::{parse_sgf, serialize_sgf, SgfParseError};
pub use tree::{
    ChildrenIter, GameTree, MainLineIter, Node, NodeId, PathIter, PropertyKey, PropertyValue,
};
