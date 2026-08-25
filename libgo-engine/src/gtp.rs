use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvError, RecvTimeoutError, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

use libgo_gtp::{parse_line, GtpCommand, GtpResponse};

use crate::config::{EngineConfig, StderrMode};
use crate::error::EngineError;

/// High-level Go AI engine controller providing typed GTP v2 command sending
/// and response streaming.
pub struct Engine {
    child: Option<Child>,
    command_tx: Option<Sender<GtpCommand>>,
    response_rx: Option<Receiver<GtpResponse>>,
    writer_handle: Option<JoinHandle<()>>,
    reader_handle: Option<JoinHandle<()>>,
    stderr_handle: Option<JoinHandle<()>>,
    stop_flag: Arc<AtomicBool>,
    graceful_timeout: Duration,
}

impl Engine {
    /// Launches an engine subprocess with default configuration from the specified executable path.
    pub fn start(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        Self::with_config(EngineConfig::new(path))
    }

    /// Launches an engine subprocess with a custom [`EngineConfig`].
    pub fn with_config(config: EngineConfig) -> Result<Self, EngineError> {
        let mut cmd = Command::new(&config.executable);
        cmd.args(&config.args);

        if let Some(ref dir) = config.working_dir {
            cmd.current_dir(dir);
        }

        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());

        match config.stderr_mode {
            StderrMode::Inherit => {
                cmd.stderr(Stdio::inherit());
            }
            StderrMode::Null => {
                cmd.stderr(Stdio::null());
            }
            StderrMode::Piped => {
                cmd.stderr(Stdio::piped());
            }
        }

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd.spawn().map_err(|err| EngineError::SpawnFailed {
            path: config.executable.to_string_lossy().to_string(),
            source: err,
        })?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| EngineError::PipeError("Failed to capture child stdin".to_string()))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| EngineError::PipeError("Failed to capture child stdout".to_string()))?;

        let stderr = child.stderr.take();
        let stop_flag = Arc::new(AtomicBool::new(false));

        let debug_logging = config.debug_logging;
        let debug_label = config.debug_label.clone().unwrap_or_else(|| "GTP".to_string());

        // 1. Typed Writer Thread: receives GtpCommand, formats to GTP string, writes and flushes
        let (cmd_tx, cmd_rx) = mpsc::channel::<GtpCommand>();
        let writer_stop = Arc::clone(&stop_flag);
        let w_label = debug_label.clone();
        let writer_handle = thread::Builder::new()
            .name("gtp-engine-writer".to_string())
            .spawn(move || {
                while !writer_stop.load(Ordering::Relaxed) {
                    match cmd_rx.recv_timeout(Duration::from_millis(50)) {
                        Ok(gtp_cmd) => {
                            let cmd_str = format!("{gtp_cmd}\n");
                            if debug_logging {
                                eprintln!("[GTP-OUT:{w_label}] >> {}", cmd_str.trim_end());
                            }
                            if stdin.write_all(cmd_str.as_bytes()).is_err() {
                                break;
                            }
                            if stdin.flush().is_err() {
                                break;
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            })
            .map_err(EngineError::Io)?;

        // 2. Typed Reader Thread: reads stdout line by line, parses with libgo-gtp, and sends GtpResponse
        let (resp_tx, resp_rx) = mpsc::channel::<GtpResponse>();
        let r_label = debug_label.clone();
        let reader_handle = thread::Builder::new()
            .name("gtp-engine-reader".to_string())
            .spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut line_buf = String::new();

                loop {
                    line_buf.clear();
                    match reader.read_line(&mut line_buf) {
                        Ok(0) => {
                            if debug_logging {
                                eprintln!("[GTP-IN:{r_label}] << [EOF / Process Stream Closed]");
                            }
                            break; // EOF
                        }
                        Ok(_) => {
                            if debug_logging {
                                eprintln!("[GTP-IN:{r_label}] << {}", line_buf.trim_end());
                            }
                            match parse_line(&line_buf) {
                                Ok(parsed) => {
                                    if !matches!(parsed, GtpResponse::Empty)
                                        && resp_tx.send(parsed).is_err()
                                    {
                                        break; // Receiver disconnected
                                    }
                                }
                                Err(err) => {
                                    if debug_logging {
                                        eprintln!(
                                            "[GTP-PARSE-ERR:{r_label}] !! {err:?} on line: {}",
                                            line_buf.trim_end()
                                        );
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            if debug_logging {
                                eprintln!("[GTP-IN-IO-ERR:{r_label}] !! {e}");
                            }
                            break;
                        }
                    }
                }
            })
            .map_err(EngineError::Io)?;

        // 3. Stderr Drainer Thread
        let e_label = debug_label;
        let stderr_handle = if let Some(stderr_pipe) = stderr {
            let handle = thread::Builder::new()
                .name("gtp-engine-stderr-drainer".to_string())
                .spawn(move || {
                    let mut reader = BufReader::new(stderr_pipe);
                    let mut line_buf = String::new();
                    while let Ok(n) = reader.read_line(&mut line_buf) {
                        if n == 0 {
                            break;
                        }
                        if debug_logging {
                            eprintln!("[GTP-STDERR:{e_label}] !! {}", line_buf.trim_end());
                        }
                        line_buf.clear();
                    }
                })
                .map_err(EngineError::Io)?;
            Some(handle)
        } else {
            None
        };

        Ok(Self {
            child: Some(child),
            command_tx: Some(cmd_tx),
            response_rx: Some(resp_rx),
            writer_handle: Some(writer_handle),
            reader_handle: Some(reader_handle),
            stderr_handle,
            stop_flag,
            graceful_timeout: config.graceful_timeout,
        })
    }

    /// Sends a strongly-typed [`GtpCommand`] to the engine.
    pub fn send(&self, cmd: GtpCommand) -> Result<(), EngineError> {
        if let Some(ref tx) = self.command_tx {
            tx.send(cmd)
                .map_err(|err| EngineError::ChannelError(err.to_string()))
        } else {
            Err(EngineError::ChannelError(
                "Command channel is closed".to_string(),
            ))
        }
    }

    /// Blocks waiting for the next typed [`GtpResponse`] from the engine.
    pub fn recv(&self) -> Result<GtpResponse, RecvError> {
        self.response_rx
            .as_ref()
            .ok_or(RecvError)?
            .recv()
    }

    /// Non-blocking attempt to receive the next [`GtpResponse`].
    pub fn try_recv(&self) -> Result<GtpResponse, TryRecvError> {
        self.response_rx
            .as_ref()
            .ok_or(TryRecvError::Disconnected)?
            .try_recv()
    }

    /// Blocks waiting for the next [`GtpResponse`] up to the given timeout.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<GtpResponse, RecvTimeoutError> {
        self.response_rx
            .as_ref()
            .ok_or(RecvTimeoutError::Disconnected)?
            .recv_timeout(timeout)
    }

    /// Returns a clone of the typed command sender channel.
    pub fn sender(&self) -> Option<Sender<GtpCommand>> {
        self.command_tx.clone()
    }

    /// Checks if the engine process is still running.
    pub fn is_running(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }

    /// Splits the engine into an independent [`EngineHandle`] and the communication channels.
    pub fn split(mut self) -> (EngineHandle, Sender<GtpCommand>, Receiver<GtpResponse>) {
        let cmd_tx = self.command_tx.take().expect("Command sender present");
        let resp_rx = self.response_rx.take().expect("Response receiver present");

        let handle = EngineHandle {
            child: self.child.take(),
            writer_handle: self.writer_handle.take(),
            reader_handle: self.reader_handle.take(),
            stderr_handle: self.stderr_handle.take(),
            stop_flag: Arc::clone(&self.stop_flag),
            graceful_timeout: self.graceful_timeout,
        };

        std::mem::forget(self);

        (handle, cmd_tx, resp_rx)
    }

    /// Gracefully stops the engine, sending a `quit` command, waiting, and killing if unresponsive.
    pub fn shutdown(&mut self) -> Result<(), EngineError> {
        if let Some(tx) = self.command_tx.take() {
            let _ = tx.send(GtpCommand::Quit);
        }

        self.stop_flag.store(true, Ordering::SeqCst);

        if let Some(mut child) = self.child.take() {
            let start = Instant::now();
            let mut exited = false;

            while start.elapsed() < self.graceful_timeout {
                match child.try_wait()? {
                    Some(_) => {
                        exited = true;
                        break;
                    }
                    None => {
                        thread::sleep(Duration::from_millis(15));
                    }
                }
            }

            if !exited {
                let _ = child.kill();
            }

            let _ = child.wait();
        }

        if let Some(handle) = self.writer_handle.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.reader_handle.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_handle.take() {
            let _ = handle.join();
        }

        Ok(())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// Controller handle managing process lifecycle when channels have been split off.
pub struct EngineHandle {
    child: Option<Child>,
    writer_handle: Option<JoinHandle<()>>,
    reader_handle: Option<JoinHandle<()>>,
    stderr_handle: Option<JoinHandle<()>>,
    stop_flag: Arc<AtomicBool>,
    graceful_timeout: Duration,
}

impl EngineHandle {
    /// Gracefully stops the engine process.
    pub fn shutdown(&mut self) -> Result<(), EngineError> {
        self.stop_flag.store(true, Ordering::SeqCst);

        if let Some(mut child) = self.child.take() {
            let start = Instant::now();
            let mut exited = false;

            while start.elapsed() < self.graceful_timeout {
                match child.try_wait()? {
                    Some(_) => {
                        exited = true;
                        break;
                    }
                    None => {
                        thread::sleep(Duration::from_millis(15));
                    }
                }
            }

            if !exited {
                let _ = child.kill();
            }

            let _ = child.wait();
        }

        if let Some(handle) = self.writer_handle.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.reader_handle.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_handle.take() {
            let _ = handle.join();
        }

        Ok(())
    }

    /// Checks if the engine process is still running.
    pub fn is_running(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
