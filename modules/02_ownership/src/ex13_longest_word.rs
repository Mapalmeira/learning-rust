/// Exercise 13. Returns the longest space-separated word of `text`. On a tie the first one wins.
///
/// The result must be a slice of `text`. An empty text gives `""`.
/// Words are measured in characters, not in bytes.
/// Only the space character `' '` separates words; tabs and newlines are ordinary characters.
pub fn longest_word(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn longest_word_is_found() {
        assert_eq!(longest_word("a quick brown fox"), "quick");
    }

    #[test_guard::test]
    fn longest_word_prefers_the_first_on_a_tie() {
        assert_eq!(longest_word("abc def"), "abc");
    }

    #[test_guard::test]
    fn longest_word_counts_characters() {
        assert_eq!(longest_word("ééé abcd"), "abcd");
    }

    #[test_guard::test]
    fn longest_word_of_empty_text() {
        assert_eq!(longest_word(""), "");
    }

    #[test_guard::test]
    fn longest_word_of_a_single_word() {
        assert_eq!(longest_word("hello"), "hello");
    }

    #[test_guard::test]
    fn longest_word_at_the_start() {
        assert_eq!(longest_word("ccc bb a"), "ccc");
    }

    #[test_guard::test]
    fn longest_word_at_the_end() {
        assert_eq!(longest_word("a bb ccc"), "ccc");
    }

    #[test_guard::test]
    fn longest_word_in_the_middle() {
        assert_eq!(longest_word("a bbb cc"), "bbb");
    }

    #[test_guard::test]
    fn longest_word_keeps_the_first_of_several_ties() {
        assert_eq!(longest_word("a ab cd ef gh"), "ab");
    }

    #[test_guard::test]
    fn longest_word_keeps_the_first_tie_even_when_a_shorter_word_comes_between() {
        assert_eq!(longest_word("ab c de"), "ab");
    }

    #[test_guard::test]
    fn longest_word_ignores_extra_spaces() {
        assert_eq!(longest_word("  a   bb  "), "bb");
    }

    #[test_guard::test]
    fn longest_word_of_only_spaces_is_empty() {
        assert_eq!(longest_word("   "), "");
    }

    #[test_guard::test]
    fn only_a_space_separates_words() {
        assert_eq!(longest_word("a\tb c"), "a\tb");
        assert_eq!(longest_word("\tab c"), "\tab");
    }

    #[test_guard::test]
    fn a_tie_of_characters_is_not_broken_by_bytes() {
        assert_eq!(longest_word("ab éé"), "ab");
        assert_eq!(longest_word("éé ab"), "éé");
    }

    #[test_guard::test]
    fn fewer_characters_lose_even_with_more_bytes() {
        assert_eq!(longest_word("😀😀 abc"), "abc");
        assert_eq!(longest_word("→→ ab c"), "→→");
    }

    #[test_guard::test]
    fn longest_word_is_a_slice_of_the_input() {
        let text = String::from("a quick fox");
        assert!(std::ptr::eq(longest_word(&text), &text[2..7]));
    }

    #[test_guard::test]
    fn longest_word_slice_of_a_multibyte_text() {
        let text = String::from("é ßß→");
        assert!(std::ptr::eq(longest_word(&text), &text[3..]));
    }
}
