use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{is_not, tag, take_while, take_while1},
    combinator::{eof, not, opt, recognize},
    error::Error,
    multi::{many0, separated_list0},
    sequence::{delimited, pair, terminated},
};

pub fn spaces(input: &str) -> IResult<&str, &str> {
    take_while(|c: char| c.is_whitespace())(input)
}

fn comment(input: &str) -> IResult<&str, &str> {
    let (input, _) = tag("//")(input)?;
    let (input, _) = opt(is_not("\n\r")).parse(input)?;
    alt((eof, spaces)).parse(input)
}

pub fn commentable_spaces(input: &str) -> IResult<&str, ()> {
    let (input, _) = spaces(input)?;
    let (input, _) = many0((comment, spaces)).parse(input)?;
    Ok((input, ()))
}

fn is_identifier_head(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '#' || c == '@'
}

fn is_identifier_tail(c: char) -> bool {
    c.is_alphanumeric() || is_identifier_head(c)
}

pub fn identifier(input: &str) -> IResult<&str, String> {
    let (input, name) = recognize(pair(
        take_while1(is_identifier_head),
        take_while(is_identifier_tail),
    ))
    .parse(input)?;
    Ok((input, name.to_string()))
}

/// `word` itself, not the beginning of a longer identifier.
pub fn keyword<'a>(
    word: &'static str,
) -> impl Parser<&'a str, Output = &'a str, Error = Error<&'a str>> {
    terminated(tag(word), not(take_while1(is_identifier_tail)))
}

/// `parser`, then any spaces and comments.
pub fn lexeme<'a, O>(
    parser: impl Parser<&'a str, Output = O, Error = Error<&'a str>>,
) -> impl Parser<&'a str, Output = O, Error = Error<&'a str>> {
    terminated(parser, commentable_spaces)
}

pub fn symbol<'a>(
    s: &'static str,
) -> impl Parser<&'a str, Output = &'a str, Error = Error<&'a str>> {
    lexeme(tag(s))
}

/// `<open> <item>, ... [,] <close>`. `item` must consume the spaces after itself.
pub fn comma_list<'a, O>(
    open: &'static str,
    item: impl Parser<&'a str, Output = O, Error = Error<&'a str>>,
    close: &'static str,
) -> impl Parser<&'a str, Output = Vec<O>, Error = Error<&'a str>> {
    delimited(
        symbol(open),
        terminated(separated_list0(symbol(","), item), opt(symbol(","))),
        tag(close),
    )
}

#[cfg(test)]
mod test_comment {
    use crate::parser::util::*;

    #[test]
    fn test_comment() {
        assert_eq!(commentable_spaces(""), Ok(("", ())));
        assert_eq!(commentable_spaces(" \t\n"), Ok(("", ())));
        assert_eq!(commentable_spaces("//"), Ok(("", ())));
        assert_eq!(commentable_spaces("// "), Ok(("", ())));
        assert_eq!(commentable_spaces("// hoge"), Ok(("", ())));
        assert_eq!(
            commentable_spaces(
                "//
                // hoge
                //"
            ),
            Ok(("", ()))
        );
        assert_eq!(
            commentable_spaces(
                "// hoge
                // fuga"
            ),
            Ok(("", ()))
        );
        assert_eq!(
            commentable_spaces(
                "// hoge

                let x = 1; // fuga"
            ),
            Ok(("let x = 1; // fuga", ()))
        );
    }

    #[test]
    fn test_identifier() {
        assert!(identifier("3").is_err());
        assert!(identifier("3x").is_err());
        assert_eq!(identifier("x").unwrap(), ("", "x".to_string()));
        assert_eq!(identifier("x0").unwrap(), ("", "x0".to_string()));
        assert_eq!(identifier("_x").unwrap(), ("", "_x".to_string()));
    }
}
