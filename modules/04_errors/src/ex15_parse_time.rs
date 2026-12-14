use std::num::ParseIntError;

/// Why a text is not a valid time of day.
#[derive(Debug, PartialEq)]
pub enum TimeError {
    /// The text is not two numbers separated by `:`.
    Format,
    /// One of the parts is not a number.
    Number(ParseIntError),
    /// The hour is above 23 or the minute above 59.
    OutOfRange,
}

/// Exercise 15a. Wraps a `ParseIntError` in `TimeError::Number`.
impl From<ParseIntError> for TimeError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// Exercise 15b. Parses a 24-hour time such as `"14:05"` into `(hours, minutes)`.
///
/// The hour is at most 23 and the minute at most 59. A negative number is a `Number` error, not an `OutOfRange` one.
/// A text with no colon or with more than one is a `Format` error, and an empty hour or minute is a `Number` error.
/// Both parts are parsed before their ranges are checked: a part that is not a number is a `Number` error even when the other part is out of range.
pub fn parse_time(text: &str) -> Result<(u8, u8), TimeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn time_is_parsed() {
        assert_eq!(parse_time("14:05"), Ok((14, 5)));
    }

    #[test_guard::test]
    fn midnight_and_last_minute() {
        assert_eq!(
            (parse_time("0:00"), parse_time(" 23:59 ")),
            (Ok((0, 0)), Ok((23, 59)))
        );
    }

    #[test_guard::test]
    fn time_without_colon() {
        assert_eq!(parse_time("1405"), Err(TimeError::Format));
    }

    #[test_guard::test]
    fn time_with_a_bad_number() {
        assert!(matches!(parse_time("ab:05"), Err(TimeError::Number(_))));
    }

    #[test_guard::test]
    fn time_out_of_range() {
        assert_eq!(
            (parse_time("24:00"), parse_time("12:60")),
            (Err(TimeError::OutOfRange), Err(TimeError::OutOfRange))
        );
    }

    fn number_error(text: &str) -> TimeError {
        TimeError::Number(text.parse::<u8>().unwrap_err())
    }

    #[test_guard::test]
    fn hours_and_minutes_stay_in_order() {
        assert_eq!(parse_time("9:41"), Ok((9, 41)));
        assert_eq!(parse_time("12:30"), Ok((12, 30)));
    }

    #[test_guard::test]
    fn single_digit_parts_and_leading_zeros_are_accepted() {
        assert_eq!(parse_time("7:5"), Ok((7, 5)));
        assert_eq!(parse_time("07:05"), Ok((7, 5)));
        assert_eq!(parse_time("0:0"), Ok((0, 0)));
    }

    #[test_guard::test]
    fn last_valid_hour_and_minute_separately() {
        assert_eq!(parse_time("23:00"), Ok((23, 0)));
        assert_eq!(parse_time("0:59"), Ok((0, 59)));
    }

    #[test_guard::test]
    fn hour_above_23_is_out_of_range() {
        for text in ["24:00", "24:59", "25:00", "99:00", "100:00"] {
            assert_eq!(
                parse_time(text),
                Err(TimeError::OutOfRange),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn minute_above_59_is_out_of_range() {
        for text in ["0:60", "23:60", "12:61", "12:99", "12:100"] {
            assert_eq!(
                parse_time(text),
                Err(TimeError::OutOfRange),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn numbers_above_u8_are_out_of_range_not_number_errors() {
        for text in ["255:00", "256:00", "1000:00", "12:255", "12:256", "12:1000"] {
            assert_eq!(
                parse_time(text),
                Err(TimeError::OutOfRange),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn a_part_that_is_not_a_number_wins_over_the_other_part_out_of_range() {
        assert_eq!(parse_time("24:xx"), Err(number_error("xx")));
        assert_eq!(parse_time("xx:60"), Err(number_error("xx")));
        assert_eq!(parse_time("99:xx"), Err(number_error("xx")));
        assert_eq!(parse_time("xx:99"), Err(number_error("xx")));
        assert_eq!(parse_time("300:"), Err(number_error("")));
        assert_eq!(parse_time(":300"), Err(number_error("")));
    }

    #[test_guard::test]
    fn a_negative_part_wins_over_the_other_part_out_of_range() {
        assert!(matches!(parse_time("24:-1"), Err(TimeError::Number(_))));
        assert!(matches!(parse_time("-1:60"), Err(TimeError::Number(_))));
    }

    #[test_guard::test]
    fn negative_parts_are_number_errors() {
        for text in ["-1:00", "12:-5", "-5:-5", "-24:00", "12:-60"] {
            assert!(
                matches!(parse_time(text), Err(TimeError::Number(_))),
                "input {text:?}"
            );
        }
    }

    #[test_guard::test]
    fn text_without_exactly_one_colon_is_a_format_error() {
        for text in ["", "   ", "1405", "14.05", "14 05", "1:2:3", "12:30:", "::"] {
            assert_eq!(parse_time(text), Err(TimeError::Format), "input {text:?}");
        }
    }

    #[test_guard::test]
    fn invalid_hour_or_minute_text_holds_the_parse_error() {
        assert_eq!(parse_time("ab:05"), Err(number_error("ab")));
        assert_eq!(parse_time("12:xx"), Err(number_error("xx")));
        assert_eq!(parse_time("é:00"), Err(number_error("é")));
    }

    #[test_guard::test]
    fn empty_hour_or_minute_is_a_number_error() {
        assert_eq!(parse_time(":30"), Err(number_error("")));
        assert_eq!(parse_time("12:"), Err(number_error("")));
        assert_eq!(parse_time(":"), Err(number_error("")));
    }

    #[test_guard::test]
    fn conversion_wraps_every_kind_of_parse_error() {
        let errors = [
            "".parse::<u8>().unwrap_err(),
            "x".parse::<u8>().unwrap_err(),
            "999".parse::<u8>().unwrap_err(),
        ];
        for error in errors {
            assert_eq!(TimeError::from(error.clone()), TimeError::Number(error));
        }
    }
}
