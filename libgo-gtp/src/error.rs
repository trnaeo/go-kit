use thiserror::Error;

/// Errors that can occur during GTP parsing or coordinate validation.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum ParseError {
    #[error("Invalid GTP color: '{0}' (expected 'B'/'W' or 'black'/'white')")]
    InvalidColor(String),

    #[error("Invalid GTP column letter: '{0}' (note: 'I' is not used in Go coordinates)")]
    InvalidColumn(char),

    #[error("Invalid GTP row number: '{0}'")]
    InvalidRow(String),

    #[error("Invalid GTP vertex: '{0}' (expected coordinate like 'D4', 'pass', or 'resign')")]
    InvalidVertex(String),

    #[error("Unknown or invalid GTP command: '{0}'")]
    InvalidCommand(String),

    #[error("Malformed GTP response line: '{0}'")]
    MalformedResponse(String),

    #[error("Malformed analysis stream: '{0}'")]
    MalformedAnalysis(String),

    #[error("Nom parser error: {0}")]
    NomError(String),

    #[error("Coordinate out of bounds: ({x}, {y}) for board size {size}")]
    OutOfBounds { x: u8, y: u8, size: usize },

    #[error("Empty input provided")]
    EmptyInput,
}
