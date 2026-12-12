use std::num::ParseIntError;

/// Exercise 13. Parses every text of `inputs` as an `i32` and returns them in order,
/// or the first error when one of them is not a number.
///
/// Review of module 3: build the `Vec` with `push` inside a `for` loop, and use `?` to stop at the first error.
/// Spaces around each number are ignored.
pub fn parse_all(inputs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_numbers_are_parsed() {
        assert_eq!(parse_all(&["1", " -2 ", "3"]), Ok(vec![1, -2, 3]));
    }

    #[test]
    fn no_inputs_give_an_empty_vector() {
        assert_eq!(parse_all(&[]), Ok(vec![]));
    }

    #[test]
    fn first_error_is_returned() {
        let expected = "x".parse::<i32>().unwrap_err();
        assert_eq!(parse_all(&["1", "x", ""]), Err(expected));
    }
}
