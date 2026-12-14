/// Exercise 8. Returns the part of `text` after the last space, or all of `text` when it has no space.
///
/// The result must be a slice of `text`, not a new `String`.
/// Only the space character `' '` separates words; tabs and newlines are ordinary characters.
pub fn last_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn last_word_after_the_last_space() {
        assert_eq!(last_word("hello brave world"), "world");
    }

    #[test_guard::test]
    fn last_word_of_a_single_word() {
        assert_eq!(last_word("hello"), "hello");
    }

    #[test_guard::test]
    fn last_word_after_a_trailing_space_is_empty() {
        assert_eq!(last_word("hello "), "");
    }

    #[test_guard::test]
    fn last_word_is_a_slice_of_the_input() {
        let text = String::from("one two");
        let word = last_word(&text);
        assert!(std::ptr::eq(word, &text[4..]));
    }

    #[test_guard::test]
    fn last_word_of_empty_text() {
        assert_eq!(last_word(""), "");
    }

    #[test_guard::test]
    fn last_word_of_a_single_space_is_empty() {
        assert_eq!(last_word(" "), "");
    }

    #[test_guard::test]
    fn last_word_of_text_starting_with_a_space() {
        assert_eq!(last_word(" hello"), "hello");
    }

    #[test_guard::test]
    fn last_word_ignores_repeated_spaces_before_it() {
        assert_eq!(last_word("a   b"), "b");
    }

    #[test_guard::test]
    fn last_word_of_one_character_words() {
        assert_eq!(last_word("a b"), "b");
    }

    #[test_guard::test]
    fn only_a_space_separates_words() {
        assert_eq!(last_word("a b\tc\nd"), "b\tc\nd");
    }

    #[test_guard::test]
    fn last_word_keeps_multibyte_characters_whole() {
        assert_eq!(last_word("a é→ ß😀"), "ß😀");
    }

    #[test_guard::test]
    fn last_word_after_a_multibyte_word() {
        assert_eq!(last_word("😀 é"), "é");
    }

    #[test_guard::test]
    fn last_word_without_space_is_the_whole_input() {
        let text = String::from("single");
        assert!(std::ptr::eq(last_word(&text), text.as_str()));
    }

    #[test_guard::test]
    fn empty_last_word_points_at_the_end_of_the_input() {
        let text = String::from("x ");
        assert!(std::ptr::eq(last_word(&text), &text[2..]));
    }
}
