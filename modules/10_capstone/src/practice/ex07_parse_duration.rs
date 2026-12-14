use std::fmt;

/// Why a duration text is invalid.
#[derive(Debug, PartialEq)]
pub enum DurationError {
    /// The text is blank.
    Empty,
    /// A number is not followed by `h`, `m` or `s`.
    MissingUnit,
    /// A unit letter other than `h`, `m` or `s`. It holds that letter.
    UnknownUnit(char),
}

/// Exercise 7a. Prints `empty duration`, `number without unit` or `unknown unit '<c>'`.
impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 7b. Parses a duration such as `"1h30m"`, `"45s"` or `"2h5s"` into a number of seconds.
///
/// The parts may come in any order and repeat; their values add up.
/// A number at the end without a unit is an error. Surrounding spaces are ignored. The total fits in a `u64`.
pub fn parse_duration(text: &str) -> Result<u64, DurationError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn hours_and_minutes() {
        assert_eq!(parse_duration("1h30m"), Ok(5400));
    }

    #[test_guard::test]
    fn parts_in_any_order() {
        assert_eq!(parse_duration(" 5s2h "), Ok(7205));
    }

    #[test_guard::test]
    fn number_without_unit() {
        assert_eq!(parse_duration("10m5"), Err(DurationError::MissingUnit));
    }

    #[test_guard::test]
    fn unit_without_number() {
        assert_eq!(parse_duration("h"), Err(DurationError::MissingUnit));
    }

    #[test_guard::test]
    fn unknown_unit() {
        let error = parse_duration("3d").unwrap_err();
        assert_eq!(
            (error.to_string(), error),
            (
                "unknown unit 'd'".to_string(),
                DurationError::UnknownUnit('d')
            )
        );
    }

    #[test_guard::test]
    fn blank_duration() {
        assert_eq!(
            parse_duration("  ").unwrap_err().to_string(),
            "empty duration"
        );
    }

    #[test_guard::test]
    fn each_unit_alone() {
        assert_eq!(
            (
                parse_duration("1h"),
                parse_duration("1m"),
                parse_duration("1s")
            ),
            (Ok(3600), Ok(60), Ok(1))
        );
    }

    #[test_guard::test]
    fn zero_is_a_valid_duration() {
        assert_eq!(parse_duration("0s"), Ok(0));
        assert_eq!(parse_duration("0h0m0s"), Ok(0));
    }

    #[test_guard::test]
    fn numbers_may_have_several_digits() {
        assert_eq!(parse_duration("90m"), Ok(5400));
        assert_eq!(parse_duration("100s"), Ok(100));
        assert_eq!(parse_duration("007s"), Ok(7));
    }

    #[test_guard::test]
    fn repeated_units_add_up() {
        assert_eq!(parse_duration("1h1h"), Ok(7200));
        assert_eq!(parse_duration("30s30s30s"), Ok(90));
    }

    #[test_guard::test]
    fn all_three_units_together() {
        assert_eq!(parse_duration("2h5s"), Ok(7205));
        assert_eq!(parse_duration("1h2m3s"), Ok(3723));
        assert_eq!(parse_duration("3s2m1h"), Ok(3723));
    }

    #[test_guard::test]
    fn results_beyond_32_bits_are_exact() {
        assert_eq!(parse_duration("5000000000s"), Ok(5_000_000_000));
        assert_eq!(parse_duration("2000000h"), Ok(7_200_000_000));
    }

    #[test_guard::test]
    fn surrounding_spaces_are_ignored() {
        assert_eq!(parse_duration("   45s"), Ok(45));
        assert_eq!(parse_duration("45s   "), Ok(45));
    }

    #[test_guard::test]
    fn empty_text_is_empty() {
        assert_eq!(parse_duration(""), Err(DurationError::Empty));
        assert_eq!(parse_duration("  "), Err(DurationError::Empty));
    }

    #[test_guard::test]
    fn number_without_unit_after_a_valid_part() {
        assert_eq!(parse_duration("5"), Err(DurationError::MissingUnit));
        assert_eq!(parse_duration("1h30"), Err(DurationError::MissingUnit));
    }

    #[test_guard::test]
    fn unknown_unit_holds_the_letter() {
        assert_eq!(parse_duration("5x3s"), Err(DurationError::UnknownUnit('x')));
        assert_eq!(parse_duration("1h2d"), Err(DurationError::UnknownUnit('d')));
    }

    #[test_guard::test]
    fn units_are_lower_case() {
        assert_eq!(parse_duration("1H"), Err(DurationError::UnknownUnit('H')));
        assert_eq!(parse_duration("1M"), Err(DurationError::UnknownUnit('M')));
        assert_eq!(parse_duration("1S"), Err(DurationError::UnknownUnit('S')));
    }

    #[test_guard::test]
    fn unknown_unit_may_be_a_multibyte_character() {
        let error = parse_duration("3é").unwrap_err();
        assert_eq!(
            (error.to_string(), error),
            (
                "unknown unit 'é'".to_string(),
                DurationError::UnknownUnit('é')
            )
        );
    }

    #[test_guard::test]
    fn display_of_each_error() {
        assert_eq!(DurationError::Empty.to_string(), "empty duration");
        assert_eq!(
            DurationError::MissingUnit.to_string(),
            "number without unit"
        );
        assert_eq!(
            DurationError::UnknownUnit('s').to_string(),
            "unknown unit 's'"
        );
    }
}
