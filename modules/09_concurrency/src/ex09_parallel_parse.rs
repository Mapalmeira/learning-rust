use std::num::ParseIntError;
use std::thread;

/// Exercise 9. Parses every input as an `i32` in its own thread and returns the numbers in order,
/// or the error of the first input (in input order) that is not a number.
/// Whitespace around a number is ignored.
pub fn parallel_parse(inputs: Vec<String>) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test_guard::test]
    fn all_numbers_parse() {
        assert_eq!(
            parallel_parse(strings(&["1", " 22 ", "-3"])),
            Ok(vec![1, 22, -3])
        );
    }

    #[test_guard::test]
    fn first_error_in_input_order() {
        let expected = "".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["1", "", "x"])), Err(expected));
    }

    #[test_guard::test]
    fn no_inputs() {
        assert_eq!(parallel_parse(vec![]), Ok(vec![]));
    }

    #[test_guard::test]
    fn whitespace_around_a_number_is_ignored() {
        assert_eq!(
            parallel_parse(strings(&["\t7\n", " 8", "9 "])),
            Ok(vec![7, 8, 9])
        );
    }

    #[test_guard::test]
    fn blank_input_is_an_error() {
        let expected = "".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["1", "   "])), Err(expected));
    }

    #[test_guard::test]
    fn extreme_values_parse() {
        assert_eq!(
            parallel_parse(strings(&["2147483647", "-2147483648", "0", "+5"])),
            Ok(vec![i32::MAX, i32::MIN, 0, 5])
        );
    }

    #[test_guard::test]
    fn out_of_range_values_report_their_error() {
        let too_big = "2147483648".parse::<i32>().unwrap_err();
        let too_small = "-2147483649".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["2147483648"])), Err(too_big));
        assert_eq!(parallel_parse(strings(&["-2147483649"])), Err(too_small));
    }

    #[test_guard::test]
    fn the_first_error_wins_even_when_it_is_of_another_kind() {
        let first = "9999999999".parse::<i32>().unwrap_err();
        assert_eq!(
            parallel_parse(strings(&["1", "9999999999", "x", ""])),
            Err(first)
        );
        let first = "x".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["x", "9999999999"])), Err(first));
    }

    #[test_guard::test]
    fn error_in_the_last_input_is_reported() {
        let expected = "1.5".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["1", "2", "1.5"])), Err(expected));
    }

    #[test_guard::test]
    fn numbers_with_inner_whitespace_are_errors() {
        let expected = "1 2".parse::<i32>().unwrap_err();
        assert_eq!(parallel_parse(strings(&["1 2"])), Err(expected));
    }

    #[test_guard::test]
    fn many_numbers_keep_their_order() {
        let inputs: Vec<String> = (0..200).map(|i| i.to_string()).collect();
        assert_eq!(parallel_parse(inputs), Ok((0..200).collect::<Vec<i32>>()));
    }
}
