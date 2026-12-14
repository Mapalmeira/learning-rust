/// Exercise 14a. Returns the first number of `numbers` doubled, or `None` when the slice is empty.
///
/// Solve it without `match` and without `if let`.
pub fn double_first(numbers: &[i32]) -> Option<i32> {
    todo!()
}

/// Exercise 14b. Returns the number of characters of the first word of `text`, or 0 when `text` is blank.
///
/// Solve it without `match` and without `if let`.
pub fn first_word_length(text: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_first_of_numbers() {
        assert_eq!(double_first(&[21, 5]), Some(42));
    }

    #[test]
    fn double_first_of_empty_slice() {
        assert_eq!(double_first(&[]), None);
    }

    #[test]
    fn first_word_length_skips_leading_spaces() {
        assert_eq!(first_word_length("   hello world"), 5);
    }

    #[test]
    fn first_word_length_of_blank_text() {
        assert_eq!(first_word_length("   "), 0);
    }
}
