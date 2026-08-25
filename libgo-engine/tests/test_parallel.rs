#![cfg(all(feature = "gtp", unix))]

use std::path::PathBuf;
use std::time::Duration;

use libgo_engine::{Engine, EngineConfig, GtpCommand, GtpResponse, StderrMode};

fn get_mock_script_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests");
    path.push("fixtures");
    path.push("mock_gtp.sh");
    path
}

#[test]
fn test_multiple_parallel_engines() {
    let script = get_mock_script_path();

    let mut engines = Vec::new();
    for _ in 0..4 {
        let config = EngineConfig::new("sh")
            .arg(script.to_str().unwrap())
            .stderr_mode(StderrMode::Piped)
            .graceful_timeout(Duration::from_millis(500));
        let engine = Engine::with_config(config).expect("Start parallel engine instance");
        engines.push(engine);
    }

    // Send commands to all instances
    for (i, engine) in engines.iter().enumerate() {
        if i % 2 == 0 {
            engine.send(GtpCommand::Name).unwrap();
        } else {
            engine.send(GtpCommand::Version).unwrap();
        }
    }

    // Verify responses independently
    for (i, engine) in engines.iter().enumerate() {
        let resp = engine.recv_timeout(Duration::from_secs(1)).unwrap();
        if i % 2 == 0 {
            assert_eq!(
                resp,
                GtpResponse::Success {
                    id: None,
                    text: "MockKataGo".to_string()
                }
            );
        } else {
            assert_eq!(
                resp,
                GtpResponse::Success {
                    id: None,
                    text: "1.15.0".to_string()
                }
            );
        }
    }

    // All engines will shut down cleanly upon drop
}
