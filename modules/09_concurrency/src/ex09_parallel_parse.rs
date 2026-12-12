use std::num::ParseIntError;
use std::thread;

/// Exercise 9. Parses every input as an `i32` in its own thread and returns the numbers in order,
/// or the error of the first input (in input order) that is not a number.
///
/// Review of module 4: each thread returns a `Result`, and `join` wraps it in another `Result`
/// that is `Err` only when the thread panicked. Collecting the inner results into
/// `Result<Vec<_>, _>` (module 5) stops at the first error.
pub fn parallel_parse(inputs: Vec<String>) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn all_numbers_parse() {
        assert_eq!(parallel_parse(strings(&["1", " 22 ", "-3"])), Ok(vec![1, 22, -3]));
    }

    #[test]
    fn first_error_in_input_order() {
        let expected = "".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["1", "", "x"])), Err(expected));
    }

    #[test]
    fn no_inputs() {
        assert_eq!(parallel_parse(vec![]), Ok(vec![]));
    }
}
