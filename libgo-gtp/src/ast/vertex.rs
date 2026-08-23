use std::fmt;
use crate::error::ParseError;

/// A move coordinate or game termination action in GTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Vertex {
    /// A specific intersection on the board: column letter (`'A'..='Z'` excluding `'I'`) and 1-based row (`1..`).
    Point(char, u8),
    /// Pass move.
    Pass,
    /// Resignation.
    Resign,
}

impl Vertex {
    /// Creates a validated `Vertex::Point` intersection.
    ///
    /// # Errors
    /// Returns `ParseError::InvalidColumn` if the column is `'I'` or outside `'A'..='Z'`.
    /// Returns `ParseError::InvalidRow` if the row is 0.
    pub fn point(col: char, row: u8) -> Result<Self, ParseError> {
        let col = col.to_ascii_uppercase();
        if col == 'I' {
            return Err(ParseError::InvalidColumn('I'));
        }
        if !col.is_ascii_uppercase() {
            return Err(ParseError::InvalidColumn(col));
        }
        if row == 0 {
            return Err(ParseError::InvalidRow("0".to_string()));
        }
        Ok(Self::Point(col, row))
    }

    /// Checks if this vertex is a pass.
    #[inline]
    pub const fn is_pass(&self) -> bool {
        matches!(self, Self::Pass)
    }

    /// Checks if this vertex is a resignation.
    #[inline]
    pub const fn is_resign(&self) -> bool {
        matches!(self, Self::Resign)
    }

    /// Returns the point coordinates `(col, row)` if this is a `Point`.
    #[inline]
    pub const fn point_coords(&self) -> Option<(char, u8)> {
        match self {
            Self::Point(col, row) => Some((*col, *row)),
            _ => None,
        }
    }

    /// Converts a column letter to a 0-based horizontal X index (0 to 24), applying the J-rule (skipping 'I').
    pub fn col_to_x(col: char) -> Result<u8, ParseError> {
        let col = col.to_ascii_uppercase();
        match col {
            'A'..='H' => Ok((col as u8) - b'A'),
            'J'..='Z' => Ok((col as u8) - b'A' - 1),
            'I' => Err(ParseError::InvalidColumn('I')),
            _ => Err(ParseError::InvalidColumn(col)),
        }
    }

    /// Converts a 0-based horizontal X index (0 to 24) to a GTP column letter, skipping 'I'.
    pub fn x_to_col(x: u8) -> Result<char, ParseError> {
        match x {
            0..=7 => Ok((b'A' + x) as char),
            8..=24 => Ok((b'A' + x + 1) as char),
            _ => Err(ParseError::InvalidColumn('?')),
        }
    }

    /// Converts the GTP vertex into 0-based `(x, y)` 2D array coordinates for a board of size `board_size`.
    /// `x`: 0 = leftmost column ('A'),
    /// `y`: 0 = topmost row (`board_size`), `board_size - 1` = bottom row (1).
    pub fn to_2d_coords(&self, board_size: usize) -> Result<(u8, u8), ParseError> {
        match self {
            Self::Point(col, row) => {
                let x = Self::col_to_x(*col)?;
                if (x as usize) >= board_size || (*row as usize) > board_size || *row == 0 {
                    return Err(ParseError::OutOfBounds {
                        x,
                        y: (board_size.saturating_sub(*row as usize)) as u8,
                        size: board_size,
                    });
                }
                let y = (board_size - (*row as usize)) as u8;
                Ok((x, y))
            }
            Self::Pass | Self::Resign => Err(ParseError::InvalidVertex(format!("{self}"))),
        }
    }

    /// Constructs a `Vertex::Point` from 0-based `(x, y)` 2D array coordinates.
    pub fn from_2d_coords(x: u8, y: u8, board_size: usize) -> Result<Self, ParseError> {
        if (x as usize) >= board_size || (y as usize) >= board_size {
            return Err(ParseError::OutOfBounds { x, y, size: board_size });
        }
        let col = Self::x_to_col(x)?;
        let row = (board_size - (y as usize)) as u8;
        Self::point(col, row)
    }
}

impl fmt::Display for Vertex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Point(col, row) => write!(f, "{col}{row}"),
            Self::Pass => write!(f, "pass"),
            Self::Resign => write!(f, "resign"),
        }
    }
}
