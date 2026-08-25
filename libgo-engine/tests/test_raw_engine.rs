#![cfg(unix)]
use std::time::Duration;
use libgo_engine::{EngineConfig, RawEngine, StderrMode};

#[test]
fn test_raw_engine_echo_roundtrip() {
    let config = EngineConfig::new("cat")
        .stderr_mode(StderrMode::Piped)
        .graceful_timeout(Duration::from_millis(500));

    let engine = RawEngine::start(config).expect("Should spawn cat");

    engine.send_line("hello go engine").expect("Send line");
    let response = engine
        .recv_line_timeout(Duration::from_secs(1))
        .expect("Receive line");

    assert_eq!(response.trim(), "hello go engine");
}

#[test]
fn test_raw_engine_split_channels() {
    let config = EngineConfig::new("cat")
        .stderr_mode(StderrMode::Null)
        .graceful_timeout(Duration::from_millis(500));

    let engine = RawEngine::start(config).expect("Should spawn cat");
    let (mut controller, tx, rx) = engine.split();

    assert!(controller.is_running());

    tx.send("line via channel\n".to_string()).unwrap();
    let resp = rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert_eq!(resp.trim(), "line via channel");

    controller.shutdown().expect("Shutdown controller");
    assert!(!controller.is_running());
}

#[test]
fn test_raw_engine_graceful_shutdown() {
    let config = EngineConfig::new("cat")
        .stderr_mode(StderrMode::Piped)
        .graceful_timeout(Duration::from_millis(500));

    let mut engine = RawEngine::start(config).expect("Should spawn cat");
    assert!(engine.is_running());

    engine.shutdown().expect("Shutdown should succeed");
    assert!(!engine.is_running());
}
