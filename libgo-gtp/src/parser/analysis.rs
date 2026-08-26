use nom::{
    bytes::complete::tag_no_case,
    character::complete::{multispace0, space0, space1},
    combinator::map_res,
    number::complete::recognize_float,
    IResult,
};
use crate::ast::analysis::{AnalysisInfo, MoveAnalysis, RootAnalysisInfo};
use crate::ast::vertex::Vertex;
use crate::parser::vertex::parse_vertex;

/// Parses a float value (e.g. "4652", "0.4652", "-1.2", "14").
fn parse_f32(input: &str) -> IResult<&str, f32> {
    map_res(recognize_float, |s: &str| s.parse::<f32>())(input)
}

/// Parses an unsigned integer.
fn parse_u64(input: &str) -> IResult<&str, u64> {
    map_res(nom::character::complete::digit1, |s: &str| {
        s.parse::<u64>()
    })(input)
}

/// Parses an unsigned 32-bit integer.
fn parse_u32(input: &str) -> IResult<&str, u32> {
    map_res(nom::character::complete::digit1, |s: &str| {
        s.parse::<u32>()
    })(input)
}

/// Normalizes winrate: if value > 1.0 (e.g. LZ integer 0..10000 format like 4652), scales to 0.0 .. 1.0.
fn normalize_winrate(val: f32) -> f32 {
    if val > 1.0 {
        val / 10000.0
    } else {
        val
    }
}

/// Normalizes prior probability (similar to winrate).
fn normalize_prior(val: f32) -> f32 {
    if val > 1.0 {
        val / 10000.0
    } else {
        val
    }
}

/// Parses a single `info move <vertex> ...` block.
pub fn parse_move_analysis(input: &str) -> IResult<&str, MoveAnalysis> {
    let (input, _) = multispace0(input)?;
    let (input, _) = tag_no_case("info")(input)?;
    let (input, _) = space1(input)?;
    let (input, _) = tag_no_case("move")(input)?;
    let (input, _) = space1(input)?;
    let (mut input, move_vertex) = parse_vertex(input)?;

    let mut visits: u64 = 0;
    let mut winrate: f32 = 0.0;
    let mut score_lead: Option<f32> = None;
    let mut score_mean: Option<f32> = None;
    let mut score_stdev: Option<f32> = None;
    let mut prior: Option<f32> = None;
    let mut order: Option<u32> = None;
    let mut utility: Option<f32> = None;
    let mut lcb: Option<f32> = None;
    let mut pv: Vec<Vertex> = Vec::new();
    let mut ownership: Option<Vec<f32>> = None;

    // Loop through key-value pairs until the next "info" or end of input
    while !input.trim_start().is_empty() {
        let (next_input, _) = space0(input)?;
        input = next_input;

        if input.is_empty() || input.starts_with("info") || input.starts_with("rootInfo") {
            break;
        }

        let (rem, token) = nom::bytes::complete::take_while1::<_, _, nom::error::Error<&str>>(|c: char| !c.is_whitespace())(input)?;

        match token {
            "visits" => {
                let (rem, _) = space1(rem)?;
                let (rem, v) = parse_u64(rem)?;
                visits = v;
                input = rem;
            }
            "winrate" => {
                let (rem, _) = space1(rem)?;
                let (rem, w) = parse_f32(rem)?;
                winrate = normalize_winrate(w);
                input = rem;
            }
            "scoreLead" => {
                let (rem, _) = space1(rem)?;
                let (rem, sl) = parse_f32(rem)?;
                score_lead = Some(sl);
                input = rem;
            }
            "scoreMean" => {
                let (rem, _) = space1(rem)?;
                let (rem, sm) = parse_f32(rem)?;
                score_mean = Some(sm);
                input = rem;
            }
            "scoreStdev" => {
                let (rem, _) = space1(rem)?;
                let (rem, ss) = parse_f32(rem)?;
                score_stdev = Some(ss);
                input = rem;
            }
            "prior" => {
                let (rem, _) = space1(rem)?;
                let (rem, pr) = parse_f32(rem)?;
                prior = Some(normalize_prior(pr));
                input = rem;
            }
            "order" => {
                let (rem, _) = space1(rem)?;
                let (rem, ord) = parse_u32(rem)?;
                order = Some(ord);
                input = rem;
            }
            "utility" => {
                let (rem, _) = space1(rem)?;
                let (rem, u) = parse_f32(rem)?;
                utility = Some(u);
                input = rem;
            }
            "lcb" => {
                let (rem, _) = space1(rem)?;
                let (rem, l) = parse_f32(rem)?;
                lcb = Some(normalize_winrate(l));
                input = rem;
            }
            "pv" => {
                let mut pv_input = rem;
                while !pv_input.trim_start().is_empty() {
                    let (rem_pv, _) = space0(pv_input)?;
                    if rem_pv.is_empty() || rem_pv.starts_with("info") {
                        pv_input = rem_pv;
                        break;
                    }
                    if is_known_key(rem_pv) {
                        pv_input = rem_pv;
                        break;
                    }
                    if let Ok((rem_v, vertex)) = parse_vertex(rem_pv) {
                        pv.push(vertex);
                        pv_input = rem_v;
                    } else {
                        break;
                    }
                }
                input = pv_input;
            }
            "ownership" => {
                let mut own_vec = Vec::new();
                let mut own_input = rem;
                while !own_input.trim_start().is_empty() {
                    let (rem_o, _) = space0(own_input)?;
                    if rem_o.is_empty() || rem_o.starts_with("info") || is_known_key(rem_o) {
                        own_input = rem_o;
                        break;
                    }
                    if let Ok((rem_val, val)) = parse_f32(rem_o) {
                        own_vec.push(val);
                        own_input = rem_val;
                    } else if let Ok((rem_tok, _)) = nom::bytes::complete::take_while1::<_, _, nom::error::Error<&str>>(|c: char| !c.is_whitespace())(rem_o) {
                        own_input = rem_tok;
                    } else {
                        break;
                    }
                }
                if !own_vec.is_empty() {
                    ownership = Some(own_vec);
                }
                input = own_input;
            }
            _ => {
                // Unknown token (e.g. utilityLcb, scoreSelfplay, isSymmetryOf, weight, etc.)
                input = rem;
            }
        }
    }

    Ok((
        input,
        MoveAnalysis {
            move_vertex,
            visits,
            winrate,
            score_lead,
            score_mean,
            score_stdev,
            prior,
            order,
            utility,
            lcb,
            pv,
            ownership,
        },
    ))
}

fn is_known_key(s: &str) -> bool {
    let token = s.trim_start().split_whitespace().next().unwrap_or("");
    matches!(
        token,
        "visits"
            | "winrate"
            | "scoreLead"
            | "scoreMean"
            | "scoreStdev"
            | "prior"
            | "order"
            | "utility"
            | "lcb"
            | "pv"
            | "ownership"
            | "policy"
            | "weightMap"
            | "rootInfo"
            | "info"
            | "utilityLcb"
            | "scoreSelfplay"
            | "weight"
            | "isSymmetryOf"
    )
}

/// Parses an entire analysis line containing one or more `info move ...` evaluations.
pub fn parse_analysis_line(input: &str) -> IResult<&str, AnalysisInfo> {
    let (mut input, _) = multispace0(input)?;
    let mut moves = Vec::new();
    let mut root_info = None;

    while !input.trim_start().is_empty() {
        let trimmed = input.trim_start();
        if trimmed.starts_with("info") {
            let (rem, m) = parse_move_analysis(input)?;
            moves.push(m);
            input = rem;
        } else if trimmed.starts_with("rootInfo") {
            let (rem, _) = tag_no_case("rootInfo")(trimmed)?;
            let mut root_input = rem;
            let mut winrate = None;
            let mut score_lead = None;
            let mut visits = None;
            let mut current_player = None;

            while !root_input.trim_start().is_empty() && !root_input.trim_start().starts_with("info") {
                let (next_r, _) = space0(root_input)?;
                root_input = next_r;
                if root_input.is_empty() || root_input.starts_with("info") {
                    break;
                }
                if let Ok((rem, _)) = tag_no_case::<_, _, nom::error::Error<&str>>("currentPlayer")(root_input) {
                    let (rem, _) = space1(rem)?;
                    if let Ok((rem, col)) = crate::parser::color::parse_color(rem) {
                        current_player = Some(col);
                        root_input = rem;
                        continue;
                    }
                } else if let Ok((rem, _)) = tag_no_case::<_, _, nom::error::Error<&str>>("winrate")(root_input) {
                    let (rem, _) = space1(rem)?;
                    if let Ok((rem, w)) = parse_f32(rem) {
                        winrate = Some(normalize_winrate(w));
                        root_input = rem;
                        continue;
                    }
                } else if let Ok((rem, _)) = tag_no_case::<_, _, nom::error::Error<&str>>("scoreLead")(root_input) {
                    let (rem, _) = space1(rem)?;
                    if let Ok((rem, sl)) = parse_f32(rem) {
                        score_lead = Some(sl);
                        root_input = rem;
                        continue;
                    }
                } else if let Ok((rem, _)) = tag_no_case::<_, _, nom::error::Error<&str>>("visits")(root_input) {
                    let (rem, _) = space1(rem)?;
                    if let Ok((rem, v)) = parse_u64(rem) {
                        visits = Some(v);
                        root_input = rem;
                        continue;
                    }
                }
                if let Ok((rem, _)) = nom::bytes::complete::take_while1::<_, _, nom::error::Error<&str>>(|c: char| !c.is_whitespace())(root_input) {
                    root_input = rem;
                } else {
                    break;
                }
            }
            root_info = Some(RootAnalysisInfo {
                visits,
                winrate,
                score_lead,
                score_stdev: None,
                ownership: None,
                current_player,
            });
            input = root_input;
        } else {
            if let Ok((rem, _)) = nom::bytes::complete::take_while1::<_, _, nom::error::Error<&str>>(|c: char| !c.is_whitespace())(trimmed) {
                input = rem;
            } else {
                break;
            }
        }
    }

    let mut top_ownership = None;
    for m in &moves {
        if let Some(ref own) = m.ownership {
            top_ownership = Some(own.clone());
            break;
        }
    }

    Ok((
        input,
        AnalysisInfo {
            moves,
            root_info,
            ownership: top_ownership,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_kata_single_move() {
        let line = "info move D16 visits 15 winrate 4652 prior 1935 order 0 pv D16 Q4 Q16 D4 scoreLead -1.2";
        let (rem, m) = parse_move_analysis(line).unwrap();
        assert_eq!(rem.trim(), "");
        assert_eq!(m.move_vertex, Vertex::Point('D', 16));
        assert_eq!(m.visits, 15);
        assert!((m.winrate - 0.4652).abs() < 1e-4);
        assert!((m.prior.unwrap() - 0.1935).abs() < 1e-4);
        assert_eq!(m.order, Some(0));
        assert_eq!(m.score_lead, Some(-1.2));
        assert_eq!(
            m.pv,
            vec![
                Vertex::Point('D', 16),
                Vertex::Point('Q', 4),
                Vertex::Point('Q', 16),
                Vertex::Point('D', 4)
            ]
        );
    }

    #[test]
    fn test_parse_multiple_moves_line() {
        let line = "info move D16 visits 1500 winrate 5400 order 0 pv D16 Q4 info move Q4 visits 800 winrate 4900 order 1 pv Q4 D16";
        let (rem, info) = parse_analysis_line(line).unwrap();
        assert_eq!(rem.trim(), "");
        assert_eq!(info.moves.len(), 2);
        assert_eq!(info.moves[0].move_vertex, Vertex::Point('D', 16));
        assert_eq!(info.moves[1].move_vertex, Vertex::Point('Q', 4));
        assert_eq!(info.best_move().unwrap().move_vertex, Vertex::Point('D', 16));
    }
}
