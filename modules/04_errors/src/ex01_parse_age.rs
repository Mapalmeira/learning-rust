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
/// A number outside the range of `u8` is still reported as `Negative` or `TooOld`.
/// A leading `+` sign is accepted. A text whose number does not fit in an `i64` is `NotANumber`.
pub fn parse_age(text: &str) -> Result<u8, AgeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn age_from_plain_number() {
        assert_eq!(parse_age("42"), Ok(42));
    }

    #[test_guard::test]
    fn age_ignores_surrounding_spaces() {
        assert_eq!(parse_age(" 7 "), Ok(7));
    }

    #[test_guard::test]
    fn age_accepts_the_maximum() {
        assert_eq!(parse_age("150"), Ok(150));
    }

    #[test_guard::test]
    fn age_rejects_text() {
        assert_eq!(parse_age("abc"), Err(AgeError::NotANumber));
    }

    #[test_guard::test]
    fn age_rejects_negative_numbers() {
        assert_eq!(parse_age("-3"), Err(AgeError::Negative));
    }

    #[test_guard::test]
    fn age_rejects_numbers_above_the_maximum() {
        assert_eq!(parse_age("200"), Err(AgeError::TooOld(200)));
    }

    #[test_guard::test]
    fn age_accepts_the_minimum() {
        assert_eq!(parse_age("0"), Ok(0));
    }

    #[test_guard::test]
    fn age_rejects_one_above_the_maximum() {
        assert_eq!(parse_age("151"), Err(AgeError::TooOld(151)));
    }

    #[test_guard::test]
    fn age_rejects_minus_one() {
        assert_eq!(parse_age("-1"), Err(AgeError::Negative));
    }

    #[test_guard::test]
    fn age_above_u8_is_too_old_not_not_a_number() {
        let cases = [
            ("255", 255),
            ("256", 256),
            ("1000", 1000),
            ("4294967296", 4_294_967_296),
            ("9223372036854775807", i64::MAX),
        ];
        for (text, number) in cases {
            assert_eq!(
                parse_age(text),
                Err(AgeError::TooOld(number)),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn age_below_i8_is_negative_not_not_a_number() {
        for text in [
            "-128",
            "-129",
            "-256",
            "-4294967296",
            "-9223372036854775808",
        ] {
            assert_eq!(parse_age(text), Err(AgeError::Negative), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn age_accepts_a_leading_plus_sign() {
        assert_eq!(parse_age("+5"), Ok(5));
        assert_eq!(parse_age("+0"), Ok(0));
        assert_eq!(parse_age(" +150 "), Ok(150));
        assert_eq!(parse_age("+151"), Err(AgeError::TooOld(151)));
    }

    #[test_guard::test]
    fn age_rejects_a_sign_without_digits_or_two_signs() {
        for text in ["+", "-", "+-5", "-+5", "++5", "--5", "+ 5"] {
            assert_eq!(parse_age(text), Err(AgeError::NotANumber), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn age_beyond_i64_is_not_a_number() {
        for text in [
            "9223372036854775808",
            "-9223372036854775809",
            "99999999999999999999",
            "+9223372036854775808",
        ] {
            assert_eq!(parse_age(text), Err(AgeError::NotANumber), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn age_rejects_text_that_is_not_an_integer() {
        for text in ["", "   ", "4 2", "1.5", "12a", "a12", "-", "٤٢", "四十二"] {
            assert_eq!(parse_age(text), Err(AgeError::NotANumber), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn age_ignores_many_surrounding_spaces() {
        assert_eq!(parse_age("   150   "), Ok(150));
        assert_eq!(parse_age("  -3  "), Err(AgeError::Negative));
        assert_eq!(parse_age("  151  "), Err(AgeError::TooOld(151)));
    }
}
