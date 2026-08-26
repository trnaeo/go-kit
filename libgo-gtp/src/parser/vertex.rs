use nom::{
    branch::alt,
    bytes::complete::tag_no_case,
    character::complete::{digit1, satisfy},
    combinator::{map_res, value},
    error::Error as NomErr,
    error::ErrorKind,
    IResult,
};
use crate::ast::vertex::Vertex;

/// Parses a board coordinate intersection (e.g. "D4", "Q16", "t19"), strictly skipping 'I'/'i' (J-rule).
pub fn parse_coord(input: &str) -> IResult<&str, Vertex> {
    // 1. Column character: 'A'..='Z' or 'a'..='z', excluding 'I'/'i'
    let (input, col_raw) = satisfy(|c| {
        let up = c.to_ascii_uppercase();
        up.is_ascii_uppercase() && up != 'I'
    })(input)?;

    // 2. Row digits: 1 to 3 digits, parsed as u8 > 0
    let (input, row_num) = map_res(digit1, |s: &str| {
        let val = s.parse::<u8>().map_err(|_| NomErr::new(s, ErrorKind::Digit))?;
        if val == 0 {
            Err(NomErr::new(s, ErrorKind::Verify))
        } else {
            Ok(val)
        }
    })(input)?;

    Ok((input, Vertex::Point(col_raw.to_ascii_uppercase(), row_num)))
}

/// Parses any vertex: a coordinate point (e.g. "D4"), "pass", or "resign".
pub fn parse_vertex(input: &str) -> IResult<&str, Vertex> {
    alt((
        value(Vertex::Pass, tag_no_case("pass")),
        value(Vertex::Pass, tag_no_case("null")),
        value(Vertex::Resign, tag_no_case("resign")),
        parse_coord,
    ))(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_vertex_coordinates() {
        assert_eq!(parse_vertex("D4").unwrap(), ("", Vertex::Point('D', 4)));
        assert_eq!(parse_vertex("q16").unwrap(), ("", Vertex::Point('Q', 16)));
        assert_eq!(parse_vertex("A1").unwrap(), ("", Vertex::Point('A', 1)));
        assert_eq!(parse_vertex("T19 rest").unwrap(), (" rest", Vertex::Point('T', 19)));
        assert_eq!(parse_vertex("H8").unwrap(), ("", Vertex::Point('H', 8)));
        assert_eq!(parse_vertex("J8").unwrap(), ("", Vertex::Point('J', 8)));
    }

    #[test]
    fn test_j_rule_rejects_i() {
        // 'I' / 'i' must NOT be accepted as a valid coordinate column
        assert!(parse_vertex("I10").is_err());
        assert!(parse_vertex("i4").is_err());
    }

    #[test]
    fn test_parse_pass_and_resign() {
        assert_eq!(parse_vertex("pass").unwrap(), ("", Vertex::Pass));
        assert_eq!(parse_vertex("PASS").unwrap(), ("", Vertex::Pass));
        assert_eq!(parse_vertex("resign").unwrap(), ("", Vertex::Resign));
        assert_eq!(parse_vertex("Resign").unwrap(), ("", Vertex::Resign));
    }
}
