use std::fmt;

/// Represents a 2D point (intersection) on a Go board.
/// `x` is the column index (0 to size-1, left to right).
/// `y` is the row index (0 to size-1, top to bottom).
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
    pub const fn is_valid(self, size: u8) -> bool {
        self.x < size && self.y < size
    }

    #[inline]
    pub const fn to_index(self, size: u8) -> usize {
        (self.y as usize) * (size as usize) + (self.x as usize)
    }

    #[inline]
    pub const fn from_index(idx: usize, size: u8) -> Option<Self> {
        let s = size as usize;
        if idx >= s * s {
            None
        } else {
            Some(Self {
                x: (idx % s) as u8,
                y: (idx / s) as u8,
            })
        }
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

    /// Parses an SGF coordinate (e.g. "pd" -> col 15, row 3).
    pub fn from_sgf(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() != 2 {
            return None;
        }
        let x_char = bytes[0] as char;
        let y_char = bytes[1] as char;

        let x = match x_char {
            'a'..='z' => (x_char as u8) - b'a',
            'A'..='Z' => (x_char as u8) - b'A' + 26,
            _ => return None,
        };

        let y = match y_char {
            'a'..='z' => (y_char as u8) - b'a',
            'A'..='Z' => (y_char as u8) - b'A' + 26,
            _ => return None,
        };

        Some(Self { x, y })
    }

    /// Formats the point as a GTP coordinate (e.g. "Q16", "D4").
    /// Columns: A-Z (skipping 'I'). Rows: 1-based from the bottom.
    pub fn to_gtp(self, size: u8) -> String {
        let col_char = match self.x {
            0..=7 => (b'A' + self.x) as char,
            8..=24 => (b'A' + self.x + 1) as char,
            _ => '?',
        };
        let row_num = size.saturating_sub(self.y);
        format!("{col_char}{row_num}")
    }

    /// Parses a GTP coordinate (e.g. "Q16", "A1").
    pub fn from_gtp(s: &str, size: u8) -> Option<Self> {
        let s = s.trim();
        if s.len() < 2 {
            return None;
        }
        let mut chars = s.chars();
        let col_char = chars.next()?.to_ascii_uppercase();
        let row_str: String = chars.collect();
        let row_num: u8 = row_str.parse().ok()?;

        if row_num == 0 || row_num > size {
            return None;
        }

        let x = match col_char {
            'A'..='H' => (col_char as u8) - b'A',
            'J'..='T' => (col_char as u8) - b'A' - 1,
            _ => return None,
        };

        if x >= size {
            return None;
        }

        let y = size - row_num;
        Some(Self { x, y })
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Player stone color: Black or White.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoneColor {
    Black,
    White,
}

impl StoneColor {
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

impl std::ops::Not for StoneColor {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        self.opponent()
    }
}

impl fmt::Display for StoneColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Black => write!(f, "Black"),
            Self::White => write!(f, "White"),
        }
    }
}

/// Supported Go board size configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardSize {
    Nine,
    Thirteen,
    Nineteen,
    Custom(u8),
}

impl BoardSize {
    #[inline]
    pub const fn size(self) -> u8 {
        match self {
            Self::Nine => 9,
            Self::Thirteen => 13,
            Self::Nineteen => 19,
            Self::Custom(s) => s,
        }
    }
}

impl From<u8> for BoardSize {
    fn from(s: u8) -> Self {
        match s {
            9 => Self::Nine,
            13 => Self::Thirteen,
            19 => Self::Nineteen,
            other => Self::Custom(other),
        }
    }
}

impl From<BoardSize> for u8 {
    fn from(b: BoardSize) -> Self {
        b.size()
    }
}

/// Keyboard modifiers active during a mouse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub command: bool,
}

impl Modifiers {
    pub const EMPTY: Self = Self {
        shift: false,
        control: false,
        alt: false,
        command: false,
    };

    #[inline]
    pub fn is_empty(&self) -> bool {
        !self.shift && !self.control && !self.alt && !self.command
    }
}

impl From<iced::keyboard::Modifiers> for Modifiers {
    fn from(m: iced::keyboard::Modifiers) -> Self {
        Self {
            shift: m.shift(),
            control: m.control(),
            alt: m.alt(),
            command: m.command(),
        }
    }
}

/// Mouse button identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Other(u16),
}

impl From<iced::mouse::Button> for MouseButton {
    fn from(b: iced::mouse::Button) -> Self {
        match b {
            iced::mouse::Button::Left => Self::Left,
            iced::mouse::Button::Right => Self::Right,
            iced::mouse::Button::Middle => Self::Middle,
            iced::mouse::Button::Other(code) => Self::Other(code),
            iced::mouse::Button::Back => Self::Other(1001),
            iced::mouse::Button::Forward => Self::Other(1002),
        }
    }
}

#[cfg(feature = "libgo-core")]
impl From<libgo_core::coord::Point> for Point {
    fn from(p: libgo_core::coord::Point) -> Self {
        Self { x: p.x, y: p.y }
    }
}

#[cfg(feature = "libgo-core")]
impl From<Point> for libgo_core::coord::Point {
    fn from(p: Point) -> Self {
        libgo_core::coord::Point { x: p.x, y: p.y }
    }
}

#[cfg(feature = "libgo-core")]
impl From<libgo_core::color::Color> for StoneColor {
    fn from(c: libgo_core::color::Color) -> Self {
        match c {
            libgo_core::color::Color::Black => Self::Black,
            libgo_core::color::Color::White => Self::White,
        }
    }
}

#[cfg(feature = "libgo-core")]
impl From<StoneColor> for libgo_core::color::Color {
    fn from(sc: StoneColor) -> Self {
        match sc {
            StoneColor::Black => libgo_core::color::Color::Black,
            StoneColor::White => libgo_core::color::Color::White,
        }
    }
}
