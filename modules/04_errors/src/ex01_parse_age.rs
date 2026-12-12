/// The highest age that `parse_age` accepts.
pub const MAX_AGE: u8 = 150;

/// The reasons why a text is not a valid age.
#[derive(Debug, PartialEq)]
pub enum AgeError {
    /// The text is not an integer.
    NotANumber,
    /// The number is below zero.
    Negative,
    /// The number is above `MAX_AGE`. It holds the rejected number.
    TooOld(i64),
}

/// Exercise 1. Parses `text` as an age between 0 and `MAX_AGE`, ignoring surrounding spaces.
///
/// Parse into an `i64` first, so that `"-3"` and `"200"` are reported as the right error
/// instead of `NotANumber`. `text.trim().parse::<i64>()` returns a `Result`; use `match` on it.
pub fn parse_age(text: &str) -> Result<u8, AgeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_from_plain_number() {
        assert_eq!(parse_age("42"), Ok(42));
    }

    #[test]
    fn age_ignores_surrounding_spaces() {
        assert_eq!(parse_age(" 7 "), Ok(7));
    }

    #[test]
    fn age_accepts_the_maximum() {
        assert_eq!(parse_age("150"), Ok(150));
    }

    #[test]
    fn age_rejects_text() {
        assert_eq!(parse_age("abc"), Err(AgeError::NotANumber));
    }

    #[test]
    fn age_rejects_negative_numbers() {
        assert_eq!(parse_age("-3"), Err(AgeError::Negative));
    }

    #[test]
    fn age_rejects_numbers_above_the_maximum() {
        assert_eq!(parse_age("200"), Err(AgeError::TooOld(200)));
    }
}
