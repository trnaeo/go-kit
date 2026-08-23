use std::path::{Path, PathBuf};
use std::time::Duration;

/// Configuration for how standard error (stderr) of the engine subprocess should be handled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StderrMode {
    /// Inherit the parent process's stderr stream directly.
    Inherit,
    /// Discard all stderr output (`/dev/null` equivalent).
    Null,
    /// Pipe stderr and quietly drain it on a dedicated background thread to prevent buffer deadlocks.
    Piped,
}

/// Configuration options for launching an engine subprocess.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Path to the engine executable binary (e.g. `katago`, `gnugo`).
    pub executable: PathBuf,
    /// Command line arguments passed to the engine.
    pub args: Vec<String>,
    /// Optional working directory for the subprocess.
    pub working_dir: Option<PathBuf>,
    /// How to handle the subprocess's standard error stream.
    pub stderr_mode: StderrMode,
    /// Graceful timeout duration before force-killing the subprocess upon shutdown or drop.
    pub graceful_timeout: Duration,
    /// Whether to print verbose GTP I/O and parser diagnostics to stderr.
    pub debug_logging: bool,
    /// Optional label for debug log messages (e.g. "GEN", "BLK", "WHT").
    pub debug_label: Option<String>,
}

impl EngineConfig {
    /// Creates a new engine configuration with default options.
    pub fn new(executable: impl AsRef<Path>) -> Self {
        Self {
            executable: executable.as_ref().to_path_buf(),
            args: Vec::new(),
            working_dir: None,
            stderr_mode: StderrMode::Piped,
            graceful_timeout: Duration::from_millis(1000),
            debug_logging: false,
            debug_label: None,
        }
    }

    /// Appends a single command line argument.
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Appends multiple command line arguments.
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for arg in args {
            self.args.push(arg.into());
        }
        self
    }

    /// Sets the working directory for the subprocess.
    pub fn working_dir(mut self, path: impl AsRef<Path>) -> Self {
        self.working_dir = Some(path.as_ref().to_path_buf());
        self
    }

    /// Sets how the subprocess stderr stream should be handled.
    pub fn stderr_mode(mut self, mode: StderrMode) -> Self {
        self.stderr_mode = mode;
        self
    }

    /// Sets the graceful shutdown timeout before sending a force kill.
    pub fn graceful_timeout(mut self, timeout: Duration) -> Self {
        self.graceful_timeout = timeout;
        self
    }

    /// Sets whether verbose debug logging is enabled.
    pub fn debug_logging(mut self, enabled: bool) -> Self {
        self.debug_logging = enabled;
        self
    }

    /// Sets the debug log label (e.g. "GEN", "BLK", "WHT").
    pub fn debug_label(mut self, label: impl Into<String>) -> Self {
        self.debug_label = Some(label.into());
        self
    }
}
