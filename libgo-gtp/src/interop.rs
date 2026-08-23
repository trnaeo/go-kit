#[cfg(feature = "interop")]
use libgo_core::{color::Color as CoreColor, color::Move as CoreMove, coord::Point as CorePoint};
#[cfg(feature = "interop")]
use crate::ast::color::Color;
#[cfg(feature = "interop")]
use crate::ast::vertex::Vertex;
#[cfg(feature = "interop")]
use crate::error::ParseError;

#[cfg(feature = "interop")]
impl From<CoreColor> for Color {
    fn from(c: CoreColor) -> Self {
        match c {
            CoreColor::Black => Self::Black,
            CoreColor::White => Self::White,
        }
    }
}

#[cfg(feature = "interop")]
impl From<Color> for CoreColor {
    fn from(c: Color) -> Self {
        match c {
            Color::Black => Self::Black,
            Color::White => Self::White,
        }
    }
}

#[cfg(feature = "interop")]
impl Vertex {
    /// Converts this `Vertex` to a `libgo_core::Point` given the board size.
    pub fn to_core_point(&self, board_size: usize) -> Result<CorePoint, ParseError> {
        let (x, y) = self.to_2d_coords(board_size)?;
        Ok(CorePoint::new(x, y))
    }

    /// Creates a `Vertex::Point` from a `libgo_core::Point` given the board size.
    pub fn from_core_point(point: CorePoint, board_size: usize) -> Result<Self, ParseError> {
        Self::from_2d_coords(point.x, point.y, board_size)
    }

    /// Converts this `Vertex` to a `libgo_core::Move` given the board size.
    pub fn to_core_move(&self, board_size: usize) -> Result<CoreMove, ParseError> {
        match self {
            Self::Pass => Ok(CoreMove::Pass),
            Self::Resign => Ok(CoreMove::Resign),
            Self::Point(..) => {
                let pt = self.to_core_point(board_size)?;
                Ok(CoreMove::Place(pt))
            }
        }
    }

    /// Creates a `Vertex` from a `libgo_core::Move` given the board size.
    pub fn from_core_move(mv: CoreMove, board_size: usize) -> Result<Self, ParseError> {
        match mv {
            CoreMove::Pass => Ok(Self::Pass),
            CoreMove::Resign => Ok(Self::Resign),
            CoreMove::Place(pt) => Self::from_core_point(pt, board_size),
        }
    }
}

#[cfg(all(test, feature = "interop"))]
mod tests {
    use super::*;

    #[test]
    fn test_core_interop_color() {
        let c = Color::Black;
        let core_c: CoreColor = c.into();
        assert_eq!(core_c, CoreColor::Black);
        let back_c: Color = core_c.into();
        assert_eq!(back_c, Color::Black);
    }

    #[test]
    fn test_core_interop_vertex_and_point() {
        let v = Vertex::Point('Q', 16);
        let pt = v.to_core_point(19).unwrap();
        // Q is 15th col (0-based: A..H=0..7, J..Q=8..15)
        // row 16 is 19 - 16 = 3 (0-based from top)
        assert_eq!(pt, CorePoint::new(15, 3));

        let back_v = Vertex::from_core_point(pt, 19).unwrap();
        assert_eq!(back_v, v);
    }

    #[test]
    fn test_core_interop_move() {
        let pass = Vertex::Pass;
        assert_eq!(pass.to_core_move(19).unwrap(), CoreMove::Pass);
        assert_eq!(Vertex::from_core_move(CoreMove::Pass, 19).unwrap(), Vertex::Pass);
    }
}
