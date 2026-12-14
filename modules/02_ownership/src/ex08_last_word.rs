/// Exercise 8. Returns the part of `text` after the last space, or all of `text` when it has no space.
///
/// The result must be a slice of `text`, not a new `String`.
pub fn last_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_word_after_the_last_space() {
        assert_eq!(last_word("hello brave world"), "world");
    }

    #[test]
    fn last_word_of_a_single_word() {
        assert_eq!(last_word("hello"), "hello");
    }

    #[test]
    fn last_word_after_a_trailing_space_is_empty() {
        assert_eq!(last_word("hello "), "");
    }

    #[test]
    fn last_word_is_a_slice_of_the_input() {
        let text = String::from("one two");
        let word = last_word(&text);
        assert!(std::ptr::eq(word, &text[4..]));
    }
}
