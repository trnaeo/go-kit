use nom::{
    bytes::complete::{tag_no_case, take_while1},
    character::complete::{digit1, space0, space1},
    combinator::{map_res, opt, rest},
    number::complete::recognize_float,
    IResult,
};
use crate::ast::command::{GtpCommand, GtpCommandLine};
use crate::parser::color::parse_color;
use crate::parser::vertex::parse_vertex;

fn parse_u32(input: &str) -> IResult<&str, u32> {
    map_res(digit1, |s: &str| s.parse::<u32>())(input)
}

fn parse_u8(input: &str) -> IResult<&str, u8> {
    map_res(digit1, |s: &str| s.parse::<u8>())(input)
}

fn parse_f32(input: &str) -> IResult<&str, f32> {
    map_res(recognize_float, |s: &str| s.parse::<f32>())(input)
}

/// Parses a command line, including an optional leading numeric sequence ID.
pub fn parse_command_line(input: &str) -> IResult<&str, GtpCommandLine> {
    let (input, _) = space0(input)?;

    // Check for optional leading ID (e.g. "10 genmove B")
    // Only treat as ID if followed by whitespace and a command word
    let (input, id) = opt(nom::sequence::terminated(parse_u32, space1))(input)?;

    let (input, command) = parse_command(input)?;

    Ok((input, GtpCommandLine { id, command }))
}

/// Parses the command name and its arguments.
pub fn parse_command(input: &str) -> IResult<&str, GtpCommand> {
    let (input, _) = space0(input)?;
    let (input, cmd_name) = take_while1(|c: char| !c.is_whitespace())(input)?;
    let cmd_lower = cmd_name.to_ascii_lowercase();

    match cmd_lower.as_str() {
        "protocol_version" => Ok((input, GtpCommand::ProtocolVersion)),
        "name" => Ok((input, GtpCommand::Name)),
        "version" => Ok((input, GtpCommand::Version)),
        "known_command" => {
            let (input, _) = space0(input)?;
            let (input, target) = take_while1(|c: char| !c.is_whitespace())(input)?;
            Ok((input, GtpCommand::KnownCommand(target.to_string())))
        }
        "list_commands" => Ok((input, GtpCommand::ListCommands)),
        "quit" => Ok((input, GtpCommand::Quit)),
        "boardsize" => {
            let (input, _) = space1(input)?;
            let (input, size) = parse_u8(input)?;
            Ok((input, GtpCommand::BoardSize(size)))
        }
        "clear_board" => Ok((input, GtpCommand::ClearBoard)),
        "komi" => {
            let (input, _) = space1(input)?;
            let (input, komi) = parse_f32(input)?;
            Ok((input, GtpCommand::Komi(komi)))
        }
        "fixed_handicap" => {
            let (input, _) = space1(input)?;
            let (input, count) = parse_u32(input)?;
            Ok((input, GtpCommand::FixedHandicap(count)))
        }
        "place_free_handicap" => {
            let (input, _) = space1(input)?;
            let (input, count) = parse_u32(input)?;
            Ok((input, GtpCommand::PlaceFreeHandicap(count)))
        }
        "set_free_handicap" => {
            let mut rem = input;
            let mut vertices = Vec::new();
            while !rem.trim_start().is_empty() {
                let (next, _) = space0(rem)?;
                if next.is_empty() {
                    rem = next;
                    break;
                }
                if let Ok((next_rem, v)) = parse_vertex(next) {
                    vertices.push(v);
                    rem = next_rem;
                } else {
                    break;
                }
            }
            Ok((rem, GtpCommand::SetFreeHandicap(vertices)))
        }
        "play" => {
            let (input, _) = space1(input)?;
            let (input, color) = parse_color(input)?;
            let (input, _) = space1(input)?;
            let (input, vertex) = parse_vertex(input)?;
            Ok((input, GtpCommand::Play(color, vertex)))
        }
        "genmove" => {
            let (input, _) = space1(input)?;
            let (input, color) = parse_color(input)?;
            Ok((input, GtpCommand::GenMove(color)))
        }
        "undo" => Ok((input, GtpCommand::Undo)),
        "time_settings" => {
            let (input, _) = space1(input)?;
            let (input, main_time) = parse_u32(input)?;
            let (input, _) = space1(input)?;
            let (input, byo_yomi_time) = parse_u32(input)?;
            let (input, _) = space1(input)?;
            let (input, byo_yomi_stones) = parse_u32(input)?;
            Ok((
                input,
                GtpCommand::TimeSettings {
                    main_time,
                    byo_yomi_time,
                    byo_yomi_stones,
                },
            ))
        }
        "time_left" => {
            let (input, _) = space1(input)?;
            let (input, color) = parse_color(input)?;
            let (input, _) = space1(input)?;
            let (input, time) = parse_u32(input)?;
            let (input, _) = space1(input)?;
            let (input, stones) = parse_u32(input)?;
            Ok((input, GtpCommand::TimeLeft { color, time, stones }))
        }
        "showboard" => Ok((input, GtpCommand::ShowBoard)),
        "final_score" => Ok((input, GtpCommand::FinalScore)),
        "final_status_list" => {
            let (input, _) = space0(input)?;
            let (input, status) = take_while1(|c: char| !c.is_whitespace())(input)?;
            Ok((input, GtpCommand::FinalStatusList(status.to_string())))
        }
        "loadsgf" => {
            let (input, _) = space0(input)?;
            let (_input, filename) = rest(input)?;
            Ok(("", GtpCommand::LoadSgf(filename.trim().to_string())))
        }
        "lz-analyze" => {
            let (input, _) = space0(input)?;
            let mut interval_centis = None;
            let mut min_moves = None;

            let mut rem = input;
            if let Ok((next, val)) = parse_u32(rem.trim_start()) {
                interval_centis = Some(val);
                rem = next;
            }

            if let Ok((next, _)) = tag_no_case::<_, _, nom::error::Error<&str>>("minmoves")(rem.trim_start()) {
                let (next, _) = space1(next)?;
                if let Ok((next, mm)) = parse_u32(next) {
                    min_moves = Some(mm);
                    rem = next;
                }
            }

            Ok((
                rem,
                GtpCommand::LzAnalyze {
                    interval_centis,
                    min_moves,
                },
            ))
        }
        "kata-analyze" => {
            let (input, _) = space0(input)?;
            let mut color = None;
            let mut interval_centis = None;
            let mut ownership = false;

            let mut rem = input;
            if let Ok((next, c)) = parse_color(rem.trim_start()) {
                color = Some(c);
                rem = next;
            }

            if let Ok((next, val)) = parse_u32(rem.trim_start()) {
                interval_centis = Some(val);
                rem = next;
            }

            if rem.contains("ownership") {
                ownership = true;
            }

            Ok((
                "",
                GtpCommand::KataAnalyze {
                    color,
                    interval_centis,
                    ownership,
                },
            ))
        }
        "lz-genmove_analyze" => {
            let (input, _) = space1(input)?;
            let (input, color) = parse_color(input)?;
            let (input, _) = space0(input)?;
            let (input, interval) = opt(parse_u32)(input)?;
            Ok((
                input,
                GtpCommand::LzGenMoveAnalyze {
                    color,
                    interval_centis: interval,
                },
            ))
        }
        _ => {
            // Generic custom command fallback
            let (input, _) = space0(input)?;
            let (input, rest_args) = rest(input)?;
            let args = rest_args
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();
            Ok((
                input,
                GtpCommand::Custom {
                    name: cmd_name.to_string(),
                    args,
                },
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::color::Color;
    use crate::ast::vertex::Vertex;

    #[test]
    fn test_parse_commands() {
        let (_, cmd) = parse_command_line("play B D4").unwrap();
        assert_eq!(cmd.id, None);
        assert_eq!(cmd.command, GtpCommand::Play(Color::Black, Vertex::Point('D', 4)));

        let (_, cmd) = parse_command_line("100 genmove W").unwrap();
        assert_eq!(cmd.id, Some(100));
        assert_eq!(cmd.command, GtpCommand::GenMove(Color::White));

        let (_, cmd) = parse_command_line("boardsize 19").unwrap();
        assert_eq!(cmd.command, GtpCommand::BoardSize(19));

        let (_, cmd) = parse_command_line("komi 6.5").unwrap();
        assert_eq!(cmd.command, GtpCommand::Komi(6.5));

        let (_, cmd) = parse_command_line("set_free_handicap D4 Q16 D16 Q4").unwrap();
        assert_eq!(
            cmd.command,
            GtpCommand::SetFreeHandicap(vec![
                Vertex::Point('D', 4),
                Vertex::Point('Q', 16),
                Vertex::Point('D', 16),
                Vertex::Point('Q', 4),
            ])
        );
    }
}
