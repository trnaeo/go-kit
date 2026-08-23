use libgo_gtp::{
    parse_command_str, Color, GtpCommand, GtpCommandLine, Vertex,
};

#[test]
fn test_all_standard_commands_roundtrip() {
    let test_cases = vec![
        (
            GtpCommandLine::new(GtpCommand::ProtocolVersion),
            "protocol_version",
        ),
        (GtpCommandLine::new(GtpCommand::Name), "name"),
        (GtpCommandLine::new(GtpCommand::Version), "version"),
        (
            GtpCommandLine::new(GtpCommand::KnownCommand("play".to_string())),
            "known_command play",
        ),
        (GtpCommandLine::new(GtpCommand::ListCommands), "list_commands"),
        (GtpCommandLine::new(GtpCommand::Quit), "quit"),
        (GtpCommandLine::new(GtpCommand::BoardSize(19)), "boardsize 19"),
        (GtpCommandLine::new(GtpCommand::ClearBoard), "clear_board"),
        (GtpCommandLine::new(GtpCommand::Komi(7.5)), "komi 7.5"),
        (
            GtpCommandLine::new(GtpCommand::FixedHandicap(4)),
            "fixed_handicap 4",
        ),
        (
            GtpCommandLine::new(GtpCommand::PlaceFreeHandicap(3)),
            "place_free_handicap 3",
        ),
        (
            GtpCommandLine::new(GtpCommand::SetFreeHandicap(vec![
                Vertex::Point('D', 4),
                Vertex::Point('Q', 16),
            ])),
            "set_free_handicap D4 Q16",
        ),
        (
            GtpCommandLine::new(GtpCommand::Play(Color::Black, Vertex::Point('D', 4))),
            "play B D4",
        ),
        (
            GtpCommandLine::new(GtpCommand::Play(Color::White, Vertex::Pass)),
            "play W pass",
        ),
        (
            GtpCommandLine::new(GtpCommand::Play(Color::Black, Vertex::Resign)),
            "play B resign",
        ),
        (GtpCommandLine::new(GtpCommand::GenMove(Color::Black)), "genmove B"),
        (GtpCommandLine::new(GtpCommand::GenMove(Color::White)), "genmove W"),
        (GtpCommandLine::new(GtpCommand::Undo), "undo"),
        (
            GtpCommandLine::new(GtpCommand::TimeSettings {
                main_time: 600,
                byo_yomi_time: 30,
                byo_yomi_stones: 5,
            }),
            "time_settings 600 30 5",
        ),
        (
            GtpCommandLine::new(GtpCommand::TimeLeft {
                color: Color::Black,
                time: 300,
                stones: 10,
            }),
            "time_left B 300 10",
        ),
        (GtpCommandLine::new(GtpCommand::ShowBoard), "showboard"),
        (GtpCommandLine::new(GtpCommand::FinalScore), "final_score"),
        (
            GtpCommandLine::new(GtpCommand::FinalStatusList("dead".to_string())),
            "final_status_list dead",
        ),
        (
            GtpCommandLine::new(GtpCommand::LoadSgf("game.sgf".to_string())),
            "loadsgf game.sgf",
        ),
    ];

    for (cmd_line, expected_str) in test_cases {
        assert_eq!(cmd_line.to_string(), expected_str);
        let parsed = parse_command_str(expected_str).unwrap();
        assert_eq!(parsed, cmd_line);
    }
}

#[test]
fn test_commands_with_id() {
    let cmd = GtpCommandLine::with_id(
        42,
        GtpCommand::Play(Color::Black, Vertex::Point('Q', 16)),
    );
    assert_eq!(cmd.to_string(), "42 play B Q16");

    let parsed = parse_command_str("42 play B Q16").unwrap();
    assert_eq!(parsed, cmd);
    assert_eq!(parsed.id, Some(42));
}

#[test]
fn test_custom_and_extension_commands() {
    let lz_cmd = GtpCommandLine::new(GtpCommand::LzAnalyze {
        interval_centis: Some(20),
        min_moves: Some(5),
    });
    assert_eq!(lz_cmd.to_string(), "lz-analyze 20 minmoves 5");
    let parsed = parse_command_str("lz-analyze 20 minmoves 5").unwrap();
    assert_eq!(parsed, lz_cmd);

    let kata_cmd = GtpCommandLine::new(GtpCommand::KataAnalyze {
        color: Some(Color::Black),
        interval_centis: Some(20),
        ownership: true,
    });
    assert_eq!(kata_cmd.to_string(), "kata-analyze B 20 ownership true");
    let parsed = parse_command_str("kata-analyze B 20 ownership true").unwrap();
    assert_eq!(parsed, kata_cmd);

    let custom_cmd = GtpCommandLine::new(GtpCommand::Custom {
        name: "my_engine_debug".to_string(),
        args: vec!["verbose".to_string(), "1".to_string()],
    });
    assert_eq!(custom_cmd.to_string(), "my_engine_debug verbose 1");
    let parsed = parse_command_str("my_engine_debug verbose 1").unwrap();
    assert_eq!(parsed, custom_cmd);
}
