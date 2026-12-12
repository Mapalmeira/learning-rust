/// Exercise 14a. Returns the first number of `numbers` doubled, or `None` when the slice is empty.
///
/// `numbers.first()` returns an `Option<&i32>`. Instead of a `match`, transform the value inside
/// with `Option::map`, which leaves `None` alone.
pub fn double_first(numbers: &[i32]) -> Option<i32> {
    todo!()
}

/// Exercise 14b. Returns the number of characters of the first word of `text`, or 0 when `text` is blank.
///
/// Review of module 2: `text.split_whitespace().next()` gives the first word as an `Option<&str>`.
/// `Option::map_or(default, f)` turns it into a number in one step.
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
