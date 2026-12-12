/// Exercise 6. Parses a yes/no answer, ignoring case and surrounding spaces.
///
/// `"yes"`, `"y"` and `"true"` give `Ok(true)`; `"no"`, `"n"` and `"false"` give `Ok(false)`.
/// Anything else gives `Err` with the message `expected yes or no, got '<text>'`, where `<text>` is the trimmed input.
/// Review of module 3: `match` on the lower-case text, with `|` to join several patterns.
pub fn parse_bool(text: &str) -> Result<bool, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yes_answers() {
        assert_eq!(
            (parse_bool("yes"), parse_bool(" Y "), parse_bool("TRUE")),
            (Ok(true), Ok(true), Ok(true))
        );
    }

    #[test]
    fn no_answers() {
        assert_eq!((parse_bool("No"), parse_bool("false")), (Ok(false), Ok(false)));
    }

    #[test]
    fn other_text_is_an_error() {
        assert_eq!(
            parse_bool("  maybe "),
            Err("expected yes or no, got 'maybe'".to_string())
        );
    }
}
