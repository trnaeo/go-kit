use crate::ast::analysis::AnalysisInfo;

/// Represents any line or block response emitted by a GTP engine.
#[derive(Debug, Clone, PartialEq)]
pub enum GtpResponse {
    /// Successful command completion (`= [id] [response]`).
    Success {
        id: Option<u32>,
        text: String,
    },
    /// Error response (`? [id] [error message]`).
    Error {
        id: Option<u32>,
        message: String,
    },
    /// Real-time streaming analysis data from KataGo / Leela Zero (`info move ...`).
    Analyze(AnalysisInfo),
    /// An empty line or comment.
    Empty,
}

impl GtpResponse {
    /// Checks if this is a success response.
    #[inline]
    pub const fn is_success(&self) -> bool {
        matches!(self, Self::Success { .. })
    }

    /// Checks if this is an error response.
    #[inline]
    pub const fn is_error(&self) -> bool {
        matches!(self, Self::Error { .. })
    }

    /// Checks if this is an analysis update.
    #[inline]
    pub const fn is_analysis(&self) -> bool {
        matches!(self, Self::Analyze(..))
    }

    /// Returns the text content if this is a success response.
    pub fn success_text(&self) -> Option<&str> {
        match self {
            Self::Success { text, .. } => Some(text.as_str()),
            _ => None,
        }
    }

    /// Returns the error message if this is an error response.
    pub fn error_message(&self) -> Option<&str> {
        match self {
            Self::Error { message, .. } => Some(message.as_str()),
            _ => None,
        }
    }

    /// Returns the sequence ID if one was present.
    pub const fn id(&self) -> Option<u32> {
        match self {
            Self::Success { id, .. } | Self::Error { id, .. } => *id,
            _ => None,
        }
    }
}
