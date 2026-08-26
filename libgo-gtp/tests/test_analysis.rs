use libgo_gtp::{parse_line, GtpResponse, Vertex};

#[test]
fn test_parse_katago_analysis_line() {
    let raw = "info move D16 visits 240 winrate 0.5342 prior 0.1872 order 0 pv D16 Q4 Q16 D4 scoreLead 1.4 scoreMean 1.8 scoreStdev 14.5 utility 0.08 lcb 0.5210";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 1);
            let m = &info.moves[0];
            assert_eq!(m.move_vertex, Vertex::Point('D', 16));
            assert_eq!(m.visits, 240);
            assert!((m.winrate - 0.5342).abs() < 1e-4);
            assert!((m.winrate_percentage() - 53.42).abs() < 1e-2);
            assert!((m.prior.unwrap() - 0.1872).abs() < 1e-4);
            assert_eq!(m.order, Some(0));
            assert_eq!(m.score_lead, Some(1.4));
            assert_eq!(m.score_mean, Some(1.8));
            assert_eq!(m.score_stdev, Some(14.5));
            assert_eq!(m.utility, Some(0.08));
            assert!((m.lcb.unwrap() - 0.5210).abs() < 1e-4);
            assert_eq!(
                m.pv,
                vec![
                    Vertex::Point('D', 16),
                    Vertex::Point('Q', 4),
                    Vertex::Point('Q', 16),
                    Vertex::Point('D', 4),
                ]
            );
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_leela_zero_analysis_line_with_scaled_integers() {
    let raw = "info move Q4 visits 5000 winrate 4850 prior 2000 order 0 pv Q4 D16 info move D16 visits 3200 winrate 4700 prior 1800 order 1 pv D16 Q4";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 2);

            let best = info.best_move().unwrap();
            assert_eq!(best.move_vertex, Vertex::Point('Q', 4));
            assert_eq!(best.visits, 5000);
            assert!((best.winrate - 0.4850).abs() < 1e-4);
            assert!((best.prior.unwrap() - 0.2000).abs() < 1e-4);

            let second = &info.moves[1];
            assert_eq!(second.move_vertex, Vertex::Point('D', 16));
            assert_eq!(second.visits, 3200);
            assert!((second.winrate - 0.4700).abs() < 1e-4);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_analysis_with_pass_in_pv() {
    let raw = "info move pass visits 120 winrate 0.9990 order 0 pv pass resign";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            let m = &info.moves[0];
            assert_eq!(m.move_vertex, Vertex::Pass);
            assert_eq!(m.pv, vec![Vertex::Pass, Vertex::Resign]);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_analysis_with_unknown_fields_forward_compatibility() {
    let raw = "info move D4 visits 100 winrate 0.55 futureParam 999 extraTag someString order 0 pv D4";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 1);
            assert_eq!(info.moves[0].move_vertex, Vertex::Point('D', 4));
            assert_eq!(info.moves[0].visits, 100);
            assert_eq!(info.moves[0].order, Some(0));
            assert_eq!(info.moves[0].pv, vec![Vertex::Point('D', 4)]);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_katago_ownership_negative_floats() {
    let raw = "info move D4 visits 250 winrate 0.552 scoreLead 1.4 order 0 pv D4 Q16 ownership -0.85 0.12 -0.99 0.04 -0.01 info move Q16 visits 120 winrate 0.521 scoreLead 0.8 order 1 pv Q16 D4 ownership -0.70 0.15 -0.80";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 2);
            assert_eq!(info.moves[0].move_vertex, Vertex::Point('D', 4));
            assert_eq!(info.moves[0].visits, 250);
            assert_eq!(info.moves[1].move_vertex, Vertex::Point('Q', 16));
            assert_eq!(info.moves[1].visits, 120);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_real_katago_output_full_line() {
    let raw = "info move D5 visits 4 utility 0.89602 winrate 0.930333 scoreMean 2.39342 scoreStdev 9.20215 scoreLead 2.39342 scoreSelfplay 3.34578 prior 0.0556193 lcb 0.775155 utilityLcb 0.461522 weight 4 order 0 pv D5 F6 info move E6 visits 4 utility 0.89602 winrate 0.930333 scoreMean 2.39342 scoreStdev 9.20215 scoreLead 2.39342 scoreSelfplay 3.34578 prior 0.0556193 lcb 0.775155 utilityLcb 0.461522 weight 4 isSymmetryOf D5 order 1 pv E6 D4 info move D6 visits 4 utility 0.862223 winrate 0.925236 scoreMean 2.40828 scoreStdev 8.66869 scoreLead 2.40828 scoreSelfplay 3.30818 prior 0.381547 lcb 0.766462 utilityLcb 0.417657 weight 4 order 2 pv D6 F6 C4 ownership 0.0516169 0.0264969 -0.016062 -0.0473992 -0.0774831 -0.0980065 -0.0992639 -0.097979 -0.116577 0.0655161 0.0352511 -0.00629264 -0.039913 -0.111345 -0.12039 -0.120252 -0.11429 -0.120151";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 3);
            assert_eq!(info.moves[0].move_vertex, Vertex::Point('D', 5));
            assert_eq!(info.moves[0].visits, 4);
            assert_eq!(info.moves[1].move_vertex, Vertex::Point('E', 6));
            assert_eq!(info.moves[2].move_vertex, Vertex::Point('D', 6));
            assert!(info.ownership().is_some());
            assert_eq!(info.ownership().unwrap().len(), 18);
            assert_eq!(info.ownership().unwrap()[0], 0.0516169);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_katago_root_info_current_player() {
    let raw = "info move D4 visits 150 winrate 0.952 scoreLead 3.5 order 0 pv D4 Q16 rootInfo currentPlayer W visits 150 winrate 0.952 scoreLead 3.5";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 1);
            assert_eq!(info.current_player(), Some(libgo_gtp::Color::White));
            assert_eq!(info.root_info.as_ref().unwrap().visits, Some(150));
            assert!((info.root_info.as_ref().unwrap().winrate.unwrap() - 0.952).abs() < 1e-4);
            assert!((info.root_info.as_ref().unwrap().score_lead.unwrap() - 3.5).abs() < 1e-4);
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}

#[test]
fn test_parse_katago_analysis_line_with_equals_prefix() {
    let raw = "= info move D4 visits 150 winrate 0.952 scoreLead 3.5 order 0 pv D4 Q16 rootInfo currentPlayer W visits 150 winrate 0.952 scoreLead 3.5";
    let resp = parse_line(raw).unwrap();
    match resp {
        GtpResponse::Analyze(info) => {
            assert_eq!(info.moves.len(), 1);
            assert_eq!(info.current_player(), Some(libgo_gtp::Color::White));
        }
        _ => panic!("Expected GtpResponse::Analyze"),
    }
}
