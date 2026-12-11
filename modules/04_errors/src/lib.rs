//! Module 4: error handling with `Result`, `?` and custom error types.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p errors`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::fmt;
use std::num::ParseIntError;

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

/// Exercise 2. Makes `AgeError` printable for humans.
///
/// The messages are `not a number`, `age cannot be negative` and `<n> is above the maximum age of 150`.
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 3. Adds the whitespace-separated integers in `input`.
///
/// An empty input sums to 0. Stop at the first token that is not an integer and return its error.
/// Write `token.parse::<i64>()?` to return the error early.
pub fn sum_numbers(input: &str) -> Result<i64, ParseIntError> {
    todo!()
}

/// The reasons why a text is not a valid point.
#[derive(Debug, PartialEq)]
pub enum PointError {
    /// The text has no comma.
    Format,
    /// One of the coordinates is not an integer. It holds the underlying error.
    Number(ParseIntError),
}

/// Exercise 4. Converts a `ParseIntError` into `PointError::Number`.
///
/// With this impl in place, `?` converts the error automatically inside `parse_point`.
impl From<ParseIntError> for PointError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// Exercise 5. Parses a point written as `"x,y"`, for example `"3,4"` or `" -1 , 5 "`.
///
/// Return `PointError::Format` when there is no comma. Use `split_once(',')` and the `?` operator.
/// `Option::ok_or` turns a missing value into an error.
pub fn parse_point(text: &str) -> Result<(i32, i32), PointError> {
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

    #[test]
    fn display_not_a_number() {
        assert_eq!(AgeError::NotANumber.to_string(), "not a number");
    }

    #[test]
    fn display_negative() {
        assert_eq!(AgeError::Negative.to_string(), "age cannot be negative");
    }

    #[test]
    fn display_too_old() {
        assert_eq!(
            AgeError::TooOld(200).to_string(),
            "200 is above the maximum age of 150"
        );
    }

    #[test]
    fn sum_of_several_numbers() {
        assert_eq!(sum_numbers("1 2 3"), Ok(6));
    }

    #[test]
    fn sum_of_negative_numbers() {
        assert_eq!(sum_numbers("10 -4"), Ok(6));
    }

    #[test]
    fn sum_of_empty_input_is_zero() {
        assert_eq!(sum_numbers(""), Ok(0));
    }

    #[test]
    fn sum_stops_at_an_invalid_token() {
        assert!(sum_numbers("1 x 3").is_err());
    }

    #[test]
    fn conversion_wraps_the_parse_error() {
        let error = "x".parse::<i32>().unwrap_err();
        assert_eq!(PointError::from(error.clone()), PointError::Number(error));
    }

    #[test]
    fn point_from_plain_text() {
        assert_eq!(parse_point("3,4"), Ok((3, 4)));
    }

    #[test]
    fn point_ignores_spaces_and_accepts_negatives() {
        assert_eq!(parse_point(" -1 , 5 "), Ok((-1, 5)));
    }

    #[test]
    fn point_without_comma() {
        assert_eq!(parse_point("3 4"), Err(PointError::Format));
    }

    #[test]
    fn point_with_invalid_coordinate() {
        assert!(matches!(parse_point("3,x"), Err(PointError::Number(_))));
    }
}
