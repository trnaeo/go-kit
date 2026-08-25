#![cfg(all(feature = "gtp", unix))]

use std::path::PathBuf;
use std::time::Duration;

use libgo_engine::{
    Color, Engine, EngineConfig, GtpCommand, GtpResponse, StderrMode, Vertex,
};

fn get_mock_script_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests");
    path.push("fixtures");
    path.push("mock_gtp.sh");
    path
}

#[test]
fn test_gtp_engine_commands_and_responses() {
    let script = get_mock_script_path();
    let config = EngineConfig::new("sh")
        .arg(script.to_str().unwrap())
        .stderr_mode(StderrMode::Piped)
        .graceful_timeout(Duration::from_millis(500));

    let engine = Engine::with_config(config).expect("Start engine");

    // 1. Protocol Version
    engine.send(GtpCommand::ProtocolVersion).unwrap();
    let resp = engine
        .recv_timeout(Duration::from_secs(1))
        .expect("Protocol version response");

    assert_eq!(
        resp,
        GtpResponse::Success {
            id: None,
            text: "2".to_string()
        }
    );

    // 2. Play command
    let vertex = Vertex::point('D', 4).unwrap();
    engine.send(GtpCommand::Play(Color::Black, vertex)).unwrap();
    let resp = engine
        .recv_timeout(Duration::from_secs(1))
        .expect("Play response");

    assert_eq!(
        resp,
        GtpResponse::Success {
            id: None,
            text: String::new()
        }
    );

    // 3. GenMove command
    engine.send(GtpCommand::GenMove(Color::Black)).unwrap();
    let resp = engine
        .recv_timeout(Duration::from_secs(1))
        .expect("Genmove response");

    assert_eq!(
        resp,
        GtpResponse::Success {
            id: None,
            text: "D4".to_string()
        }
    );
}

#[test]
fn test_gtp_engine_streaming_analysis() {
    let script = get_mock_script_path();
    let config = EngineConfig::new("sh")
        .arg(script.to_str().unwrap())
        .stderr_mode(StderrMode::Piped)
        .graceful_timeout(Duration::from_millis(500));

    let engine = Engine::with_config(config).expect("Start engine");

    // Send KataAnalyze typed command
    engine
        .send(GtpCommand::KataAnalyze {
            color: None,
            interval_centis: Some(10),
            ownership: false,
        })
        .unwrap();

    let resp = engine
        .recv_timeout(Duration::from_secs(1))
        .expect("Analysis response");

    if let GtpResponse::Analyze(info) = resp {
        let best = info.best_move().expect("Best move");
        assert_eq!(best.move_vertex, Vertex::point('D', 4).unwrap());
        assert_eq!(best.visits, 1500);
        assert!((best.winrate - 0.542).abs() < 1e-3);
        assert_eq!(best.score_lead, Some(2.3));
    } else {
        panic!("Expected GtpResponse::Analyze, got {:?}", resp);
    }
}

#[test]
fn test_gtp_engine_split_and_channels() {
    let script = get_mock_script_path();
    let config = EngineConfig::new("sh")
        .arg(script.to_str().unwrap())
        .stderr_mode(StderrMode::Null)
        .graceful_timeout(Duration::from_millis(500));

    let engine = Engine::with_config(config).expect("Start engine");
    let (mut handle, tx, rx) = engine.split();

    assert!(handle.is_running());

    tx.send(GtpCommand::Name).unwrap();
    let resp = rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert_eq!(
        resp,
        GtpResponse::Success {
            id: None,
            text: "MockKataGo".to_string()
        }
    );

    handle.shutdown().expect("Shutdown handle");
    assert!(!handle.is_running());
}
