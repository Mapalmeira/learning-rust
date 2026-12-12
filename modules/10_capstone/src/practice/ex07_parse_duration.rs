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
/// Review of modules 1, 3 and 4. Walk the characters: digits build up a number
/// (`c.to_digit(10)` gives it as an `Option<u32>`), and a letter closes it with its unit.
/// The parts may come in any order and repeat; their values add up. A number at the end without a unit is an error.
/// Surrounding spaces are ignored.
pub fn parse_duration(text: &str) -> Result<u64, DurationError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hours_and_minutes() {
        assert_eq!(parse_duration("1h30m"), Ok(5400));
    }

    #[test]
    fn parts_in_any_order() {
        assert_eq!(parse_duration(" 5s2h "), Ok(7205));
    }

    #[test]
    fn number_without_unit() {
        assert_eq!(parse_duration("10m5"), Err(DurationError::MissingUnit));
    }

    #[test]
    fn unit_without_number() {
        assert_eq!(parse_duration("h"), Err(DurationError::MissingUnit));
    }

    #[test]
    fn unknown_unit() {
        let error = parse_duration("3d").unwrap_err();
        assert_eq!((error.to_string(), error), ("unknown unit 'd'".to_string(), DurationError::UnknownUnit('d')));
    }

    #[test]
    fn blank_duration() {
        assert_eq!(parse_duration("  ").unwrap_err().to_string(), "empty duration");
    }
}
