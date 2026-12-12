/// Exercise 13. Parses every text of `inputs` as an age from 0 to 150 and keeps only the valid ones, in order.
///
/// Review of module 4: invalid texts are skipped, not reported.
/// `filter_map` keeps the `Some` values of a closure that returns an `Option`; `Result::ok` turns a `Result` into one.
/// Spaces around the numbers are ignored.
pub fn valid_ages(inputs: &[&str]) -> Vec<u8> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_ages_are_skipped() {
        assert_eq!(valid_ages(&["42", "abc", " 7 ", "-1", "151", "150"]), vec![42, 7, 150]);
    }

    #[test]
    fn no_valid_ages() {
        assert_eq!(valid_ages(&["x", "1000"]), Vec::<u8>::new());
    }
}
