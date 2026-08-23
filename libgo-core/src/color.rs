use std::fmt;
use std::ops::Not;
use crate::coord::{CoordError, Point};

/// Player color in a Go game: Black or White.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Black,
    White,
}

impl Color {
    #[inline]
    pub const fn opponent(self) -> Self {
        match self {
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }

    #[inline]
    pub const fn to_char(self) -> char {
        match self {
            Self::Black => 'B',
            Self::White => 'W',
        }
    }
}

impl Not for Color {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        self.opponent()
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Black => write!(f, "Black"),
            Self::White => write!(f, "White"),
        }
    }
}

/// A move in a Go game: either placing a stone, passing, or resigning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    Place(Point),
    Pass,
    Resign,
}

impl Move {
    #[inline]
    pub const fn is_pass(self) -> bool {
        matches!(self, Self::Pass)
    }

    #[inline]
    pub const fn is_resign(self) -> bool {
        matches!(self, Self::Resign)
    }

    #[inline]
    pub const fn point(self) -> Option<Point> {
        match self {
            Self::Place(p) => Some(p),
            _ => None,
        }
    }

    /// Parses an SGF move value (e.g. "pd" -> Place(Point(15, 3)), "" or "tt" -> Pass on standard boards).
    pub fn from_sgf(s: &str, board_size: usize) -> Result<Self, CoordError> {
        let s = s.trim();
        if s.is_empty() {
            return Ok(Self::Pass);
        }
        // In older SGF conventions for 19x19 or smaller, "tt" was sometimes used for pass when board <= 19
        if s == "tt" && board_size <= 19 {
            return Ok(Self::Pass);
        }
        let pt = Point::from_sgf(s)?;
        if !pt.is_valid(board_size) {
            return Err(CoordError::OutOfBounds {
                x: pt.x,
                y: pt.y,
                size: board_size,
            });
        }
        Ok(Self::Place(pt))
    }

    /// Converts move into SGF move value string (e.g. "pd" or "").
    pub fn to_sgf(self) -> String {
        match self {
            Self::Place(pt) => pt.to_sgf(),
            Self::Pass | Self::Resign => String::new(),
        }
    }

    /// Formats the move as a GTP command argument (e.g. "Q16", "pass", "resign").
    pub fn to_gtp(self, board_size: usize) -> String {
        match self {
            Self::Place(pt) => pt.to_gtp(board_size),
            Self::Pass => "pass".to_string(),
            Self::Resign => "resign".to_string(),
        }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Place(pt) => write!(f, "{pt}"),
            Self::Pass => write!(f, "Pass"),
            Self::Resign => write!(f, "Resign"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_toggle() {
        assert_eq!(!Color::Black, Color::White);
        assert_eq!(!Color::White, Color::Black);
        assert_eq!(Color::Black.opponent(), Color::White);
    }

    #[test]
    fn test_move_sgf() {
        let mv = Move::Place(Point::new(3, 4));
        assert_eq!(mv.to_sgf(), "de");
        assert_eq!(Move::from_sgf("de", 19).unwrap(), mv);
        assert_eq!(Move::from_sgf("", 19).unwrap(), Move::Pass);
        assert_eq!(Move::from_sgf("tt", 19).unwrap(), Move::Pass);
    }
}
