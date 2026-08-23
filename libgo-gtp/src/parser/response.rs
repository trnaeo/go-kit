use nom::{
    branch::alt,
    character::complete::{char as nom_char, digit0, space0},
    combinator::rest,
    IResult,
};
use crate::ast::response::GtpResponse;

/// Parses the response prefix: either '=' (Success) or '?' (Error), with an optional numeric ID.
pub fn parse_header(input: &str) -> IResult<&str, (char, Option<u32>)> {
    let (input, marker) = alt((nom_char('='), nom_char('?')))(input)?;
    let (input, id_str) = digit0(input)?;
    let id = if id_str.is_empty() {
        None
    } else {
        id_str.parse::<u32>().ok()
    };
    let (input, _) = space0(input)?;
    Ok((input, (marker, id)))
}

/// Parses a standard GTP response line or text block into `GtpResponse::Success` or `GtpResponse::Error`.
pub fn parse_response(input: &str) -> IResult<&str, GtpResponse> {
    let trimmed = input.trim_start();
    let (input, (marker, id)) = parse_header(trimmed)?;
    let (input, content) = rest(input)?;
    let text = content.trim().to_string();

    match marker {
        '=' => Ok((input, GtpResponse::Success { id, text })),
        '?' => Ok((input, GtpResponse::Error { id, message: text })),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_success_response() {
        let (rem, resp) = parse_response("=42 D4\n\n").unwrap();
        assert_eq!(rem, "");
        assert_eq!(
            resp,
            GtpResponse::Success {
                id: Some(42),
                text: "D4".to_string()
            }
        );

        let (_, resp) = parse_response("= D4").unwrap();
        assert_eq!(
            resp,
            GtpResponse::Success {
                id: None,
                text: "D4".to_string()
            }
        );

        let (_, resp) = parse_response("=").unwrap();
        assert_eq!(
            resp,
            GtpResponse::Success {
                id: None,
                text: "".to_string()
            }
        );
    }

    #[test]
    fn test_parse_error_response() {
        let (_, resp) = parse_response("?10 illegal move").unwrap();
        assert_eq!(
            resp,
            GtpResponse::Error {
                id: Some(10),
                message: "illegal move".to_string()
            }
        );

        let (_, resp) = parse_response("? cannot play").unwrap();
        assert_eq!(
            resp,
            GtpResponse::Error {
                id: None,
                message: "cannot play".to_string()
            }
        );
    }
}
