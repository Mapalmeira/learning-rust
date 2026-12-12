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

/// Exercise 15a. Wraps a `ParseIntError` so that `?` converts it.
impl From<ParseIntError> for TimeError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// Exercise 15b. Parses a 24-hour time such as `"14:05"` into `(hours, minutes)`.
///
/// Review of exercise 5, with one more error case: check the ranges after parsing.
/// Parse each part as a `u8`; a negative number is then already a `Number` error.
pub fn parse_time(text: &str) -> Result<(u8, u8), TimeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_parsed() {
        assert_eq!(parse_time("14:05"), Ok((14, 5)));
    }

    #[test]
    fn midnight_and_last_minute() {
        assert_eq!((parse_time("0:00"), parse_time(" 23:59 ")), (Ok((0, 0)), Ok((23, 59))));
    }

    #[test]
    fn time_without_colon() {
        assert_eq!(parse_time("1405"), Err(TimeError::Format));
    }

    #[test]
    fn time_with_a_bad_number() {
        assert!(matches!(parse_time("ab:05"), Err(TimeError::Number(_))));
    }

    #[test]
    fn time_out_of_range() {
        assert_eq!(
            (parse_time("24:00"), parse_time("12:60")),
            (Err(TimeError::OutOfRange), Err(TimeError::OutOfRange))
        );
    }
}
