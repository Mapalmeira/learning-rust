/// Exercise 14a. Returns the first number of `numbers` doubled, or `None` when the slice is empty.
/// The doubled number fits in an `i32`.
///
/// Solve it without `match` and without `if let`.
pub fn double_first(numbers: &[i32]) -> Option<i32> {
    todo!()
}

/// Exercise 14b. Returns the number of characters of the first word of `text`, or 0 when `text` is blank.
/// Words are separated by whitespace.
///
/// Solve it without `match` and without `if let`.
pub fn first_word_length(text: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn double_first_of_numbers() {
        assert_eq!(double_first(&[21, 5]), Some(42));
    }

    #[test_guard::test]
    fn double_first_of_empty_slice() {
        assert_eq!(double_first(&[]), None);
    }

    #[test_guard::test]
    fn first_word_length_skips_leading_spaces() {
        assert_eq!(first_word_length("   hello world"), 5);
    }

    #[test_guard::test]
    fn first_word_length_of_blank_text() {
        assert_eq!(first_word_length("   "), 0);
    }

    #[test_guard::test]
    fn double_first_uses_only_the_first_number() {
        assert_eq!(double_first(&[3, 100, 200]), Some(6));
    }

    #[test_guard::test]
    fn double_first_of_a_single_number() {
        assert_eq!(double_first(&[8]), Some(16));
    }

    #[test_guard::test]
    fn double_first_of_zero_and_negative_numbers() {
        assert_eq!(double_first(&[0, 5]), Some(0));
        assert_eq!(double_first(&[-4, 5]), Some(-8));
    }

    #[test_guard::test]
    fn double_first_near_the_limits_of_i32() {
        assert_eq!(double_first(&[i32::MAX / 2]), Some(i32::MAX - 1));
        assert_eq!(double_first(&[i32::MIN / 2]), Some(i32::MIN));
    }

    #[test_guard::test]
    fn first_word_length_of_a_single_word() {
        assert_eq!(first_word_length("hello"), 5);
    }

    #[test_guard::test]
    fn first_word_length_stops_at_the_first_space() {
        assert_eq!(first_word_length("hi there everyone"), 2);
        assert_eq!(first_word_length("a   b"), 1);
    }

    #[test_guard::test]
    fn first_word_length_of_the_empty_text() {
        assert_eq!(first_word_length(""), 0);
    }

    #[test_guard::test]
    fn first_word_length_skips_leading_tabs_and_newlines() {
        assert_eq!(first_word_length("\t\n word"), 4);
        assert_eq!(first_word_length("word\nother"), 4);
    }

    #[test_guard::test]
    fn first_word_length_of_whitespace_other_than_spaces() {
        assert_eq!(first_word_length("\t\n"), 0);
    }

    #[test_guard::test]
    fn first_word_length_ignores_trailing_whitespace() {
        assert_eq!(first_word_length("word  "), 4);
    }

    #[test_guard::test]
    fn first_word_length_counts_characters_not_bytes() {
        assert_eq!(first_word_length("héllo wörld"), 5);
        assert_eq!(first_word_length("日本語 テスト"), 3);
    }

    #[test_guard::test]
    fn first_word_length_of_a_single_character() {
        assert_eq!(first_word_length("x y"), 1);
    }
}
