use std::path::Path;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::Duration;

use libgo_engine::{Engine, EngineConfig, GtpCommand, GtpResponse};

/// Tests connection to an external Go AI engine by launching it, sending `name` and `version`,
/// and waiting for valid GTP responses within a timeout.
pub async fn test_engine_connection(
    executable: String,
    args: String,
    working_dir: Option<String>,
    timeout: Duration,
) -> Result<String, String> {
    // Run blocking process test on a background thread so the GUI does not freeze
    let (tx, rx) = iced::futures::channel::oneshot::channel();

    thread::spawn(move || {
        let result = test_engine_blocking(&executable, &args, working_dir.as_deref(), timeout);
        let _ = tx.send(result);
    });

    rx.await
        .map_err(|_| "Test task canceled or crashed".to_string())?
}

fn test_engine_blocking(
    executable: &str,
    args: &str,
    working_dir: Option<&str>,
    timeout: Duration,
) -> Result<String, String> {
    if !Path::new(executable).exists() && !is_executable_in_path(executable) {
        return Err(format!("Executable file not found: '{executable}'"));
    }

    let mut config = EngineConfig::new(executable);
    if !args.trim().is_empty() {
        for arg in args.split_whitespace() {
            config = config.arg(arg);
        }
    }
    if let Some(dir) = working_dir {
        config = config.working_dir(dir);
    }
    config = config.graceful_timeout(Duration::from_millis(500));

    let mut engine = Engine::with_config(config)
        .map_err(|e| format!("Failed to launch engine process: {e}"))?;

    // 1. Send 'name'
    engine
        .send(GtpCommand::Name)
        .map_err(|e| format!("Failed to send 'name' command: {e}"))?;

    let name = match engine.recv_timeout(timeout) {
        Ok(GtpResponse::Success { text, .. }) => text,
        Ok(GtpResponse::Error { message, .. }) => return Err(format!("Engine error response: {message}")),
        Ok(_) => "Unknown engine".to_string(),
        Err(RecvTimeoutError::Timeout) => {
            return Err(format!("Timeout ({}s) waiting for engine response", timeout.as_secs()));
        }
        Err(RecvTimeoutError::Disconnected) => {
            return Err("Engine process terminated or exited unexpectedly (connection closed). Check arguments/model paths.".to_string());
        }
    };

    // 2. Send 'version'
    engine
        .send(GtpCommand::Version)
        .map_err(|e| format!("Failed to send 'version' command: {e}"))?;

    let version = match engine.recv_timeout(Duration::from_secs(3)) {
        Ok(GtpResponse::Success { text, .. }) => text,
        Ok(GtpResponse::Error { message, .. }) => message,
        Ok(_) => String::new(),
        Err(_) => String::new(),
    };

    let _ = engine.shutdown();

    let full_info = if version.is_empty() {
        name
    } else {
        format!("{name} ({version})")
    };

    Ok(full_info)
}

fn is_executable_in_path(executable: &str) -> bool {
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let full_path = dir.join(executable);
            if full_path.is_file() {
                return true;
            }
        }
    }
    false
}
