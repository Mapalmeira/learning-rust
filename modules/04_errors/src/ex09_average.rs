use std::num::ParseIntError;

/// Why an average cannot be computed.
#[derive(Debug, PartialEq)]
pub enum AverageError {
    /// The input holds no number.
    Empty,
    /// A token is not an integer.
    Parse(ParseIntError),
}

/// Exercise 9a. Wraps a `ParseIntError` in `AverageError::Parse`.
impl From<ParseIntError> for AverageError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// Exercise 9b. Returns the average of the whitespace-separated integers in `input`.
///
/// Returns `Empty` when there is no number at all.
/// Each number and the sum fit in an `i64`.
pub fn average(input: &str) -> Result<f64, AverageError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_average(input: &str, expected: f64) {
        match average(input) {
            Ok(got) => assert!(
                (got - expected).abs() < 1e-6,
                "input {input:?}: got {got}, expected {expected}"
            ),
            Err(error) => panic!("input {input:?}: unexpected error {error:?}"),
        }
    }

    #[test_guard::test]
    fn average_of_several_numbers() {
        assert_average("1 2 3 4", 2.5);
    }

    #[test_guard::test]
    fn average_of_negative_numbers() {
        assert_average("-2 -4", -3.0);
    }

    #[test_guard::test]
    fn average_of_nothing_is_an_error() {
        assert_eq!(average("   "), Err(AverageError::Empty));
    }

    #[test_guard::test]
    fn average_with_a_bad_token() {
        assert!(matches!(average("1 two 3"), Err(AverageError::Parse(_))));
    }

    #[test_guard::test]
    fn average_of_a_single_number() {
        assert_average("7", 7.0);
        assert_average("-7", -7.0);
        assert_average("0", 0.0);
    }

    #[test_guard::test]
    fn average_of_zeros_is_zero() {
        assert_average("0 0 0", 0.0);
    }

    #[test_guard::test]
    fn average_that_cancels_out_is_zero() {
        assert_average("-1 1", 0.0);
    }

    #[test_guard::test]
    fn average_divides_by_the_count_of_numbers() {
        assert_average("10 20 30", 20.0);
        assert_average("1 2", 1.5);
        assert_average("0 0 0 0 8", 1.6);
    }

    #[test_guard::test]
    fn average_is_not_rounded_to_an_integer() {
        assert_average("0 0 1", 1.0 / 3.0);
    }

    #[test_guard::test]
    fn average_accepts_any_whitespace() {
        assert_average("  1\t2\n3  4 ", 2.5);
    }

    #[test_guard::test]
    fn average_of_empty_text_is_an_error() {
        assert_eq!(average(""), Err(AverageError::Empty));
        assert_eq!(average(" \t\n "), Err(AverageError::Empty));
    }

    #[test_guard::test]
    fn average_does_not_overflow_when_the_sum_is_large() {
        assert_average("2147483647 2147483647 2147483647", 2147483647.0);
        assert_average("-2147483648 -2147483648", -2147483648.0);
    }

    #[test_guard::test]
    fn average_holds_the_parse_error_of_the_bad_token() {
        let expected = "two".parse::<i64>().unwrap_err();
        assert_eq!(average("1 two 3"), Err(AverageError::Parse(expected)));
    }

    #[test_guard::test]
    fn average_rejects_decimal_numbers() {
        assert!(matches!(average("1 2.5"), Err(AverageError::Parse(_))));
    }

    #[test_guard::test]
    fn average_reports_the_first_bad_token() {
        let expected = "x".parse::<i64>().unwrap_err();
        assert_eq!(
            average("1 x 99999999999999999999"),
            Err(AverageError::Parse(expected))
        );
    }

    #[test_guard::test]
    fn conversion_wraps_every_kind_of_parse_error() {
        let errors = [
            "".parse::<i32>().unwrap_err(),
            "x".parse::<i32>().unwrap_err(),
            "99999999999".parse::<i32>().unwrap_err(),
        ];
        for error in errors {
            assert_eq!(
                AverageError::from(error.clone()),
                AverageError::Parse(error)
            );
        }
    }
}
