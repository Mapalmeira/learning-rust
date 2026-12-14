/// Exercise 13. Returns the longest space-separated word of `text`. On a tie the first one wins.
///
/// The result must be a slice of `text`. An empty text gives `""`.
/// Words are measured in characters, not in bytes.
pub fn longest_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_word_is_found() {
        assert_eq!(longest_word("a quick brown fox"), "quick");
    }

    #[test]
    fn longest_word_prefers_the_first_on_a_tie() {
        assert_eq!(longest_word("abc def"), "abc");
    }

    #[test]
    fn longest_word_counts_characters() {
        assert_eq!(longest_word("ééé abcd"), "abcd");
    }

    #[test]
    fn longest_word_of_empty_text() {
        assert_eq!(longest_word(""), "");
    }
}
