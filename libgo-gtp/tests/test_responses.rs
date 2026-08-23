use libgo_gtp::{parse_line, GtpResponse};

#[test]
fn test_success_responses() {
    let cases = vec![
        ("= D4\n\n", GtpResponse::Success { id: None, text: "D4".to_string() }),
        ("=42 D4\n\n", GtpResponse::Success { id: Some(42), text: "D4".to_string() }),
        ("= \n\n", GtpResponse::Success { id: None, text: "".to_string() }),
        ("=\n\n", GtpResponse::Success { id: None, text: "".to_string() }),
        ("=100\n\n", GtpResponse::Success { id: Some(100), text: "".to_string() }),
        ("= KataGo 1.14.0", GtpResponse::Success { id: None, text: "KataGo 1.14.0".to_string() }),
    ];

    for (raw, expected) in cases {
        let parsed = parse_line(raw).unwrap();
        assert_eq!(parsed, expected);
        assert!(parsed.is_success());
        assert!(!parsed.is_error());
    }
}

#[test]
fn test_error_responses() {
    let cases = vec![
        ("? unknown command\n\n", GtpResponse::Error { id: None, message: "unknown command".to_string() }),
        ("?42 illegal move\n\n", GtpResponse::Error { id: Some(42), message: "illegal move".to_string() }),
        ("?\n\n", GtpResponse::Error { id: None, message: "".to_string() }),
    ];

    for (raw, expected) in cases {
        let parsed = parse_line(raw).unwrap();
        assert_eq!(parsed, expected);
        assert!(parsed.is_error());
        assert!(!parsed.is_success());
    }
}

#[test]
fn test_comments_and_empty_lines() {
    assert_eq!(parse_line("").unwrap(), GtpResponse::Empty);
    assert_eq!(parse_line("   \n").unwrap(), GtpResponse::Empty);
    assert_eq!(parse_line("# GTP engine log started").unwrap(), GtpResponse::Empty);
    assert_eq!(parse_line("   # indented comment").unwrap(), GtpResponse::Empty);
}
