#![allow(clippy::module_inception)]

pub mod bitboard;
pub mod masks;

pub use bitboard::{BitBoard, BitBoardIndexIter, BitBoardPointIter};
pub use masks::{BoardMasks, MASKS_13, MASKS_19, MASKS_9};
