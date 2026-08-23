use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoordError {
    InvalidSgf(char),
    InvalidSgfLength,
    InvalidGtpLetter(char),
    InvalidGtpNumber,
    OutOfBounds { x: u8, y: u8, size: usize },
    InvalidIndex { index: usize, size: usize },
}

impl fmt::Display for CoordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSgf(c) => write!(f, "Invalid SGF coordinate character: '{c}'"),
            Self::InvalidSgfLength => write!(f, "SGF coordinate must be 2 characters (or empty for pass)"),
            Self::InvalidGtpLetter(c) => write!(f, "Invalid GTP column letter: '{c}'"),
            Self::InvalidGtpNumber => write!(f, "Invalid GTP row number"),
            Self::OutOfBounds { x, y, size } => write!(f, "Coordinate ({x}, {y}) is out of bounds for board size {size}"),
            Self::InvalidIndex { index, size } => write!(f, "Index {index} is out of bounds for board size {size}"),
        }
    }
}

impl std::error::Error for CoordError {}

/// Represents a 2D point (intersection) on a Go board.
/// `x` is the column index (0 to N-1, left to right).
/// `y` is the row index (0 to N-1, top to bottom).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Point {
    pub x: u8,
    pub y: u8,
}

impl Point {
    #[inline]
    pub const fn new(x: u8, y: u8) -> Self {
        Self { x, y }
    }

    #[inline]
    pub const fn is_valid(self, size: usize) -> bool {
        (self.x as usize) < size && (self.y as usize) < size
    }

    #[inline]
    pub const fn to_index(self, size: usize) -> usize {
        (self.y as usize) * size + (self.x as usize)
    }

    #[inline]
    pub const fn from_index(idx: usize, size: usize) -> Result<Self, CoordError> {
        if idx >= size * size {
            return Err(CoordError::InvalidIndex { index: idx, size });
        }
        let x = (idx % size) as u8;
        let y = (idx / size) as u8;
        Ok(Self { x, y })
    }

    /// Parses an SGF coordinate (e.g. "pd" -> col 15, row 3).
    /// In SGF: 'a' = 0, 'b' = 1, etc.
    pub fn from_sgf(s: &str) -> Result<Self, CoordError> {
        let bytes = s.as_bytes();
        if bytes.len() != 2 {
            return Err(CoordError::InvalidSgfLength);
        }
        let x_char = bytes[0] as char;
        let y_char = bytes[1] as char;

        let x = match x_char {
            'a'..='z' => (x_char as u8) - b'a',
            'A'..='Z' => (x_char as u8) - b'A' + 26,
            _ => return Err(CoordError::InvalidSgf(x_char)),
        };

        let y = match y_char {
            'a'..='z' => (y_char as u8) - b'a',
            'A'..='Z' => (y_char as u8) - b'A' + 26,
            _ => return Err(CoordError::InvalidSgf(y_char)),
        };

        Ok(Self { x, y })
    }

    /// Formats the point as an SGF coordinate (e.g. "pd").
    pub fn to_sgf(self) -> String {
        let col = if self.x < 26 {
            (b'a' + self.x) as char
        } else {
            (b'A' + self.x - 26) as char
        };
        let row = if self.y < 26 {
            (b'a' + self.y) as char
        } else {
            (b'A' + self.y - 26) as char
        };
        format!("{col}{row}")
    }

    /// Parses a GTP coordinate (e.g. "Q16", "A1", "T19").
    /// GTP skips 'I' / 'i' to avoid confusion with 'J' or '1'.
    /// GTP rows are 1-based from the bottom, columns are A..Z (no I).
    pub fn from_gtp(s: &str, size: usize) -> Result<Self, CoordError> {
        let s = s.trim();
        if s.len() < 2 {
            return Err(CoordError::InvalidGtpNumber);
        }
        let mut chars = s.chars();
        let col_char = chars.next().unwrap().to_ascii_uppercase();
        let row_str: String = chars.collect();
        let row_num: usize = row_str.parse().map_err(|_| CoordError::InvalidGtpNumber)?;

        if row_num == 0 || row_num > size {
            return Err(CoordError::OutOfBounds {
                x: 0,
                y: (row_num.saturating_sub(1)) as u8,
                size,
            });
        }

        let x = match col_char {
            'A'..='H' => (col_char as u8) - b'A',
            'J'..='T' => (col_char as u8) - b'A' - 1,
            _ => return Err(CoordError::InvalidGtpLetter(col_char)),
        };

        if (x as usize) >= size {
            return Err(CoordError::OutOfBounds {
                x,
                y: 0,
                size,
            });
        }

        let y = (size - row_num) as u8;
        Ok(Self { x, y })
    }

    /// Formats the point as a GTP coordinate (e.g. "Q16").
    pub fn to_gtp(self, size: usize) -> String {
        let col_char = match self.x {
            0..=7 => (b'A' + self.x) as char,
            8..=24 => (b'A' + self.x + 1) as char,
            _ => '?',
        };
        let row_num = size.saturating_sub(self.y as usize);
        format!("{col_char}{row_num}")
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_sgf_conversion() {
        let p = Point::new(15, 3); // "pd" (p is 15th col 0-based, d is 3rd row 0-based)
        assert_eq!(p.to_sgf(), "pd");
        let parsed = Point::from_sgf("pd").unwrap();
        assert_eq!(parsed, p);

        let corner = Point::new(0, 0);
        assert_eq!(corner.to_sgf(), "aa");
        assert_eq!(Point::from_sgf("aa").unwrap(), corner);
    }

    #[test]
    fn test_point_gtp_conversion() {
        // Standard 19x19: Q16 is col 15, row 3 (since 19 - 16 = 3)
        // A=0, B=1, C=2, D=3, E=4, F=5, G=6, H=7, J=8, K=9, L=10, M=11, N=12, O=13, P=14, Q=15
        let p = Point::new(15, 3);
        assert_eq!(p.to_gtp(19), "Q16");
        let parsed = Point::from_gtp("Q16", 19).unwrap();
        assert_eq!(parsed, p);

        // A1 on 19x19 is col 0, row 18
        let a1 = Point::new(0, 18);
        assert_eq!(a1.to_gtp(19), "A1");
        assert_eq!(Point::from_gtp("A1", 19).unwrap(), a1);
    }

    #[test]
    fn test_index_conversion() {
        let p = Point::new(3, 2);
        let idx = p.to_index(19);
        assert_eq!(idx, 2 * 19 + 3);
        let p2 = Point::from_index(idx, 19).unwrap();
        assert_eq!(p, p2);
    }
}
