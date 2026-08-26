pub mod analysis;
pub mod color;
pub mod command;
pub mod response;
pub mod vertex;

use crate::ast::analysis::AnalysisInfo;
use crate::ast::command::GtpCommandLine;
use crate::ast::response::GtpResponse;
use crate::error::ParseError;

pub use analysis::{parse_analysis_line, parse_move_analysis};
pub use color::parse_color;
pub use command::{parse_command, parse_command_line};
pub use response::{parse_header, parse_response};
pub use vertex::{parse_coord, parse_vertex};

/// Parses any incoming GTP engine line (Success, Error, Analysis info, comment, or empty).
///
/// This is the primary parsing facade for incoming engine data.
pub fn parse_line(line: &str) -> Result<GtpResponse, ParseError> {
    let trimmed = line.trim();

    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(GtpResponse::Empty);
    }

    if trimmed.starts_with('=') || trimmed.starts_with('?') {
        match parse_response(trimmed) {
            Ok((_, resp)) => {
                if let GtpResponse::Success { ref text, .. } = resp {
                    let inner_trim = text.trim_start();
                    if inner_trim.starts_with("info ") || inner_trim.starts_with("info\t") || inner_trim.starts_with("rootInfo") {
                        if let Ok((_, info)) = parse_analysis_line(inner_trim) {
                            return Ok(GtpResponse::Analyze(info));
                        }
                    }
                }
                return Ok(resp);
            }
            Err(e) => return Err(ParseError::MalformedResponse(format!("{e}"))),
        }
    }

    if trimmed.starts_with("info ") || trimmed.starts_with("info\t") || trimmed.starts_with("rootInfo") {
        return match parse_analysis_line(trimmed) {
            Ok((_, info)) => Ok(GtpResponse::Analyze(info)),
            Err(e) => Err(ParseError::MalformedAnalysis(format!("{e}"))),
        };
    }

    Err(ParseError::MalformedResponse(line.to_string()))
}

/// Parses an outgoing or incoming GTP command string into a typed `GtpCommandLine`.
pub fn parse_command_str(input: &str) -> Result<GtpCommandLine, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    match parse_command_line(trimmed) {
        Ok((_, cmd)) => Ok(cmd),
        Err(e) => Err(ParseError::InvalidCommand(format!("{e}"))),
    }
}

/// Parses a raw KataGo / Leela Zero analysis string into `AnalysisInfo`.
pub fn parse_analysis_str(input: &str) -> Result<AnalysisInfo, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    match parse_analysis_line(trimmed) {
        Ok((_, info)) => Ok(info),
        Err(e) => Err(ParseError::MalformedAnalysis(format!("{e}"))),
    }
}
