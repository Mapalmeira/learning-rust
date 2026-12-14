use std::num::ParseIntError;

/// Exercise 13. Parses every text of `inputs` as an `i32` and returns them in order,
/// or the first error when one of them is not a number.
///
/// Spaces around each number are ignored.
pub fn parse_all(inputs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn all_numbers_are_parsed() {
        assert_eq!(parse_all(&["1", " -2 ", "3"]), Ok(vec![1, -2, 3]));
    }

    #[test_guard::test]
    fn no_inputs_give_an_empty_vector() {
        assert_eq!(parse_all(&[]), Ok(vec![]));
    }

    #[test_guard::test]
    fn first_error_is_returned() {
        let expected = "x".parse::<i32>().unwrap_err();
        assert_eq!(parse_all(&["1", "x", ""]), Err(expected));
    }

    #[test_guard::test]
    fn single_input_is_parsed() {
        assert_eq!(parse_all(&["7"]), Ok(vec![7]));
    }

    #[test_guard::test]
    fn order_of_the_inputs_is_kept() {
        assert_eq!(parse_all(&["3", "1", "2", "1"]), Ok(vec![3, 1, 2, 1]));
    }

    #[test_guard::test]
    fn limits_of_i32_are_accepted() {
        assert_eq!(
            parse_all(&["2147483647", "-2147483648", "0"]),
            Ok(vec![i32::MAX, i32::MIN, 0])
        );
    }

    #[test_guard::test]
    fn numbers_beyond_i32_are_errors() {
        assert_eq!(
            parse_all(&["2147483648"]),
            Err("2147483648".parse::<i32>().unwrap_err())
        );
        assert_eq!(
            parse_all(&["-2147483649"]),
            Err("-2147483649".parse::<i32>().unwrap_err())
        );
    }

    #[test_guard::test]
    fn empty_text_is_an_error() {
        assert_eq!(parse_all(&[""]), Err("".parse::<i32>().unwrap_err()));
    }

    #[test_guard::test]
    fn whitespace_only_text_is_an_error() {
        assert_eq!(parse_all(&["   "]), Err("".parse::<i32>().unwrap_err()));
    }

    #[test_guard::test]
    fn first_error_wins_over_later_errors() {
        assert_eq!(parse_all(&["x", ""]), Err("x".parse::<i32>().unwrap_err()));
        assert_eq!(parse_all(&["", "x"]), Err("".parse::<i32>().unwrap_err()));
    }

    #[test_guard::test]
    fn spaces_inside_a_number_are_an_error() {
        assert_eq!(parse_all(&["1 2"]), Err("1 2".parse::<i32>().unwrap_err()));
    }
}
