use std::io;
use thiserror::Error;

/// Errors that can occur when managing, spawning, or communicating with an engine process.
#[derive(Debug, Error)]
pub enum EngineError {
    /// Failed to spawn the engine process.
    #[error("Failed to spawn engine process '{path}': {source}")]
    SpawnFailed {
        path: String,
        #[source]
        source: io::Error,
    },

    /// Failed to capture or open standard I/O pipes (stdin, stdout, or stderr).
    #[error("Failed to capture standard I/O pipe: {0}")]
    PipeError(String),

    /// Failed to send a command or message through the internal MPSC channel.
    #[error("Channel communication error: {0}")]
    ChannelError(String),

    /// The engine process terminated unexpectedly.
    #[error("Engine process terminated unexpectedly with exit status: {0:?}")]
    ProcessTerminated(Option<i32>),

    /// Engine failed to respond or shutdown within the specified timeout.
    #[error("Operation timed out after {0:?}")]
    Timeout(std::time::Duration),

    /// Underlying standard I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// Error parsing a GTP response from the engine.
    #[cfg(feature = "gtp")]
    #[error("GTP parse error: {0}")]
    GtpParse(#[from] libgo_gtp::ParseError),
}
