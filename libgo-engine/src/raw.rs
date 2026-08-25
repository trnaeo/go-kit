use std::io::{BufRead, BufReader, Write};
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

use crate::config::{EngineConfig, StderrMode};
use crate::error::EngineError;

/// Raw process controller managing stdin/stdout background threads and lifecycle.
///
/// Communicates via raw strings over standard MPSC channels without assuming
/// any specific protocol syntax.
pub struct RawEngine {
    child: Option<Child>,
    command_tx: Option<Sender<String>>,
    response_rx: Option<Receiver<String>>,
    writer_handle: Option<JoinHandle<()>>,
    reader_handle: Option<JoinHandle<()>>,
    stderr_handle: Option<JoinHandle<()>>,
    stop_flag: Arc<AtomicBool>,
    graceful_timeout: Duration,
}

impl RawEngine {
    /// Launches an engine subprocess with the given configuration.
    pub fn start(config: EngineConfig) -> Result<Self, EngineError> {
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

        // 1. Writer Thread: reads lines from channel, writes to child stdin, and flushes
        let (cmd_tx, cmd_rx) = mpsc::channel::<String>();
        let writer_stop = Arc::clone(&stop_flag);
        let writer_handle = thread::Builder::new()
            .name("engine-writer".to_string())
            .spawn(move || {
                while !writer_stop.load(Ordering::Relaxed) {
                    match cmd_rx.recv_timeout(Duration::from_millis(50)) {
                        Ok(line) => {
                            let to_write = if line.ends_with('\n') {
                                line
                            } else {
                                format!("{line}\n")
                            };

                            if stdin.write_all(to_write.as_bytes()).is_err() {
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

        // 2. Reader Thread: reads lines from child stdout and sends to response channel
        let (resp_tx, resp_rx) = mpsc::channel::<String>();
        let reader_handle = thread::Builder::new()
            .name("engine-reader".to_string())
            .spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut line_buf = String::new();

                loop {
                    line_buf.clear();
                    match reader.read_line(&mut line_buf) {
                        Ok(0) => break, // EOF: subprocess closed stdout
                        Ok(_) => {
                            if resp_tx.send(line_buf.clone()).is_err() {
                                break; // Receiver dropped
                            }
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(EngineError::Io)?;

        // 3. Stderr Drainer Thread (if stderr is piped)
        let stderr_handle = if let Some(stderr_pipe) = stderr {
            let handle = thread::Builder::new()
                .name("engine-stderr-drainer".to_string())
                .spawn(move || {
                    let mut reader = BufReader::new(stderr_pipe);
                    let mut line_buf = String::new();
                    while let Ok(n) = reader.read_line(&mut line_buf) {
                        if n == 0 {
                            break;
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

    /// Sends a raw line of text to the engine's stdin.
    pub fn send_line(&self, line: impl AsRef<str>) -> Result<(), EngineError> {
        if let Some(ref tx) = self.command_tx {
            tx.send(line.as_ref().to_string())
                .map_err(|err| EngineError::ChannelError(err.to_string()))
        } else {
            Err(EngineError::ChannelError(
                "Command channel is closed".to_string(),
            ))
        }
    }

    /// Blocks waiting for the next raw line from the engine's stdout.
    pub fn recv_line(&self) -> Result<String, RecvError> {
        self.response_rx
            .as_ref()
            .ok_or(RecvError)?
            .recv()
    }

    /// Non-blocking check for the next line from the engine.
    pub fn try_recv_line(&self) -> Result<String, TryRecvError> {
        self.response_rx
            .as_ref()
            .ok_or(TryRecvError::Disconnected)?
            .try_recv()
    }

    /// Blocks waiting for the next line up to the given timeout.
    pub fn recv_line_timeout(&self, timeout: Duration) -> Result<String, RecvTimeoutError> {
        self.response_rx
            .as_ref()
            .ok_or(RecvTimeoutError::Disconnected)?
            .recv_timeout(timeout)
    }

    /// Returns a clone of the command sender channel.
    pub fn sender(&self) -> Option<Sender<String>> {
        self.command_tx.clone()
    }

    /// Checks if the engine subprocess is still actively running.
    pub fn is_running(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }

    /// Splits the engine into an independent controller handle and the raw communication channels.
    pub fn split(mut self) -> (RawEngineController, Sender<String>, Receiver<String>) {
        let cmd_tx = self.command_tx.take().expect("Command sender present");
        let resp_rx = self.response_rx.take().expect("Response receiver present");

        let controller = RawEngineController {
            child: self.child.take(),
            writer_handle: self.writer_handle.take(),
            reader_handle: self.reader_handle.take(),
            stderr_handle: self.stderr_handle.take(),
            stop_flag: Arc::clone(&self.stop_flag),
            graceful_timeout: self.graceful_timeout,
        };

        std::mem::forget(self);

        (controller, cmd_tx, resp_rx)
    }

    /// Gracefully shuts down the subprocess, falling back to a force kill if it hangs.
    pub fn shutdown(&mut self) -> Result<(), EngineError> {
        self.stop_flag.store(true, Ordering::SeqCst);
        drop(self.command_tx.take());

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

            // Always wait to prevent zombie processes
            let _ = child.wait();
        }

        // Join threads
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

impl Drop for RawEngine {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// Controller handle managing process lifecycle when channels have been split off.
pub struct RawEngineController {
    child: Option<Child>,
    writer_handle: Option<JoinHandle<()>>,
    reader_handle: Option<JoinHandle<()>>,
    stderr_handle: Option<JoinHandle<()>>,
    stop_flag: Arc<AtomicBool>,
    graceful_timeout: Duration,
}

impl RawEngineController {
    /// Shuts down the subprocess safely.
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

    /// Checks if the engine subprocess is still running.
    pub fn is_running(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }
}

impl Drop for RawEngineController {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
