use nom::{
    branch::alt,
    bytes::complete::tag_no_case,
    combinator::value,
    IResult,
};
use crate::ast::color::Color;

/// Parses a player color ('B', 'W', "black", "white", case-insensitively).
pub fn parse_color(input: &str) -> IResult<&str, Color> {
    alt((
        value(Color::Black, tag_no_case("black")),
        value(Color::White, tag_no_case("white")),
        value(Color::Black, tag_no_case("b")),
        value(Color::White, tag_no_case("w")),
    ))(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_color() {
        assert_eq!(parse_color("B").unwrap(), ("", Color::Black));
        assert_eq!(parse_color("w").unwrap(), ("", Color::White));
        assert_eq!(parse_color("Black").unwrap(), ("", Color::Black));
        assert_eq!(parse_color("WHITE rest").unwrap(), (" rest", Color::White));
        assert!(parse_color("X").is_err());
    }
}
