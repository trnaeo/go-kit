use std::fmt;
use std::ops::Not;
use crate::error::ParseError;

/// Player color in GTP: Black or White.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Black,
    White,
}

impl Color {
    /// Returns the opposing color.
    #[inline]
    pub const fn opponent(self) -> Self {
        match self {
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }

    /// Returns the standard single uppercase character representation ('B' or 'W').
    #[inline]
    pub const fn to_char(self) -> char {
        match self {
            Self::Black => 'B',
            Self::White => 'W',
        }
    }

    /// Parses color from standard GTP single character ('B'/'b' or 'W'/'w').
    pub fn from_char(c: char) -> Result<Self, ParseError> {
        match c {
            'b' | 'B' => Ok(Self::Black),
            'w' | 'W' => Ok(Self::White),
            _ => Err(ParseError::InvalidColor(c.to_string())),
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
            Self::Black => write!(f, "B"),
            Self::White => write!(f, "W"),
        }
    }
}
