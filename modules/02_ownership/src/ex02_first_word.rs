/// Exercise 2. Returns the part of `text` before the first space, or all of `text` when it has no space.
///
/// The result must be a slice of `text`, not a new `String`.
/// Only the space character `' '` separates words; tabs and newlines are ordinary characters.
pub fn first_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn first_word_stops_at_the_first_space() {
        assert_eq!(first_word("hello brave world"), "hello");
    }

    #[test_guard::test]
    fn first_word_of_a_single_word() {
        assert_eq!(first_word("hello"), "hello");
    }

    #[test_guard::test]
    fn first_word_of_empty_text() {
        assert_eq!(first_word(""), "");
    }

    #[test_guard::test]
    fn first_word_of_text_starting_with_a_space_is_empty() {
        assert_eq!(first_word(" hello"), "");
    }

    #[test_guard::test]
    fn first_word_of_a_single_space_is_empty() {
        assert_eq!(first_word(" "), "");
    }

    #[test_guard::test]
    fn first_word_ignores_repeated_spaces_after_it() {
        assert_eq!(first_word("a   b"), "a");
    }

    #[test_guard::test]
    fn first_word_of_one_character_words() {
        assert_eq!(first_word("a b"), "a");
    }

    #[test_guard::test]
    fn first_word_keeps_a_trailing_space_out() {
        assert_eq!(first_word("hello "), "hello");
    }

    #[test_guard::test]
    fn only_a_space_separates_words() {
        assert_eq!(first_word("a\tb\nc d"), "a\tb\nc");
    }

    #[test_guard::test]
    fn first_word_keeps_multibyte_characters_whole() {
        assert_eq!(first_word("é→😀 ß"), "é→😀");
    }

    #[test_guard::test]
    fn first_word_is_a_slice_of_the_input() {
        let text = String::from("one two");
        assert!(std::ptr::eq(first_word(&text), &text[..3]));
    }

    #[test_guard::test]
    fn first_word_without_space_is_the_whole_input() {
        let text = String::from("single");
        assert!(std::ptr::eq(first_word(&text), text.as_str()));
    }

    #[test_guard::test]
    fn empty_first_word_points_at_the_start_of_the_input() {
        let text = String::from(" x");
        assert!(std::ptr::eq(first_word(&text), &text[..0]));
    }
}
