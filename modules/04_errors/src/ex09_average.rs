use std::num::ParseIntError;

/// Why an average cannot be computed.
#[derive(Debug, PartialEq)]
pub enum AverageError {
    /// The input holds no number.
    Empty,
    /// A token is not an integer.
    Parse(ParseIntError),
}

/// Exercise 9a. Wraps a `ParseIntError` in `AverageError::Parse`, so that `?` converts it.
///
/// Review of exercise 4.
impl From<ParseIntError> for AverageError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// Exercise 9b. Returns the average of the whitespace-separated integers in `input`.
///
/// Return `Empty` when there is no number at all. Review of exercise 3: use `?` on each parse.
/// Convert the sum and the count to `f64` with `as f64` before dividing.
pub fn average(input: &str) -> Result<f64, AverageError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_of_several_numbers() {
        assert_eq!(average("1 2 3 4"), Ok(2.5));
    }

    #[test]
    fn average_of_negative_numbers() {
        assert_eq!(average("-2 -4"), Ok(-3.0));
    }

    #[test]
    fn average_of_nothing_is_an_error() {
        assert_eq!(average("   "), Err(AverageError::Empty));
    }

    #[test]
    fn average_with_a_bad_token() {
        assert!(matches!(average("1 two 3"), Err(AverageError::Parse(_))));
    }
}
