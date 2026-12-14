use std::num::ParseIntError;

/// Exercise 3. Adds the whitespace-separated integers in `input`.
///
/// An empty input sums to 0. Stop at the first token that is not an integer and return its error.
/// The sum fits in an `i64`.
pub fn sum_numbers(input: &str) -> Result<i64, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn sum_of_several_numbers() {
        assert_eq!(sum_numbers("1 2 3"), Ok(6));
    }

    #[test_guard::test]
    fn sum_of_negative_numbers() {
        assert_eq!(sum_numbers("10 -4"), Ok(6));
    }

    #[test_guard::test]
    fn sum_of_empty_input_is_zero() {
        assert_eq!(sum_numbers(""), Ok(0));
    }

    #[test_guard::test]
    fn sum_stops_at_an_invalid_token() {
        assert!(sum_numbers("1 x 3").is_err());
    }

    #[test_guard::test]
    fn sum_of_a_single_number() {
        assert_eq!(sum_numbers("5"), Ok(5));
    }

    #[test_guard::test]
    fn sum_of_whitespace_only_input_is_zero() {
        assert_eq!(sum_numbers("  \t \n "), Ok(0));
    }

    #[test_guard::test]
    fn sum_accepts_any_whitespace_between_numbers() {
        assert_eq!(sum_numbers("  1\t2\n\n  3   "), Ok(6));
    }

    #[test_guard::test]
    fn sum_that_cancels_out_is_zero() {
        assert_eq!(sum_numbers("5 -5"), Ok(0));
    }

    #[test_guard::test]
    fn sum_accepts_numbers_beyond_i32() {
        assert_eq!(sum_numbers("3000000000 1"), Ok(3_000_000_001));
        assert_eq!(sum_numbers("9223372036854775807"), Ok(i64::MAX));
        assert_eq!(sum_numbers("-9223372036854775808"), Ok(i64::MIN));
    }

    #[test_guard::test]
    fn sum_reports_the_error_of_the_invalid_token() {
        let expected = "x".parse::<i64>().unwrap_err();
        assert_eq!(sum_numbers("1 x 3"), Err(expected));
    }

    #[test_guard::test]
    fn sum_reports_the_first_invalid_token_only() {
        let expected = "x".parse::<i64>().unwrap_err();
        assert_eq!(sum_numbers("1 x 99999999999999999999"), Err(expected));
    }

    #[test_guard::test]
    fn sum_rejects_a_token_that_overflows_i64() {
        let expected = "9223372036854775808".parse::<i64>().unwrap_err();
        assert_eq!(sum_numbers("1 9223372036854775808"), Err(expected));
    }

    #[test_guard::test]
    fn sum_rejects_decimal_numbers() {
        assert!(sum_numbers("1 2.5").is_err());
    }
}
