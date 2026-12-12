use std::num::ParseIntError;

/// Exercise 3. Adds the whitespace-separated integers in `input`.
///
/// An empty input sums to 0. Stop at the first token that is not an integer and return its error.
/// Write `token.parse::<i64>()?` to return the error early.
pub fn sum_numbers(input: &str) -> Result<i64, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
