/// Exercise 4. Returns the words of `text` that start with `prefix`, in order. Words are separated by whitespace, and an empty `prefix` matches every word.
/// Whitespace means any Unicode whitespace character, such as a tab, a newline or U+00A0.
///
/// The words must stay valid after `prefix` is gone.
pub fn words_starting_with<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn words_are_selected_by_prefix() {
        assert_eq!(
            words_starting_with("apple banana avocado", "a"),
            vec!["apple", "avocado"]
        );
    }

    #[test_guard::test]
    fn words_outlive_the_prefix() {
        let text = "apple banana avocado";
        let words = {
            let prefix = String::from("b");
            words_starting_with(text, &prefix)
        };
        assert_eq!(words, vec!["banana"]);
    }

    #[test_guard::test]
    fn no_word_matches_the_prefix() {
        assert!(words_starting_with("apple", "z").is_empty());
    }

    #[test_guard::test]
    fn empty_prefix_matches_every_word() {
        assert_eq!(words_starting_with("a bb  ccc", ""), vec!["a", "bb", "ccc"]);
    }

    #[test_guard::test]
    fn empty_text_has_no_matching_words() {
        assert!(words_starting_with("", "a").is_empty());
        assert!(words_starting_with("   ", "").is_empty());
    }

    #[test_guard::test]
    fn prefix_is_matched_at_the_start_only() {
        assert_eq!(words_starting_with("banana ab cab", "ab"), vec!["ab"]);
    }

    #[test_guard::test]
    fn whole_word_equal_to_the_prefix_matches() {
        assert_eq!(words_starting_with("go gopher", "go"), vec!["go", "gopher"]);
    }

    #[test_guard::test]
    fn word_shorter_than_the_prefix_does_not_match() {
        assert!(words_starting_with("ab", "abc").is_empty());
    }

    #[test_guard::test]
    fn matching_is_case_sensitive() {
        assert_eq!(words_starting_with("Apple apple", "a"), vec!["apple"]);
    }

    #[test_guard::test]
    fn repeated_matching_words_are_all_returned_in_order() {
        assert_eq!(words_starting_with("ab ac ab", "a"), vec!["ab", "ac", "ab"]);
    }

    #[test_guard::test]
    fn words_are_split_on_any_whitespace() {
        assert_eq!(
            words_starting_with("a1\tb\na2\r\n a3", "a"),
            vec!["a1", "a2", "a3"]
        );
    }

    #[test_guard::test]
    fn multibyte_prefix_and_words() {
        assert_eq!(
            words_starting_with("éclair école ecole →x", "é"),
            vec!["éclair", "école"]
        );
        assert_eq!(words_starting_with("→a →b a→", "→"), vec!["→a", "→b"]);
    }

    #[test_guard::test]
    fn words_are_slices_of_the_text() {
        let text = String::from("xx apple");
        let words = words_starting_with(&text, "a");
        assert_eq!(words[0].as_ptr() as usize, text.as_ptr() as usize + 3);
    }

    #[test_guard::test]
    fn every_word_outlives_a_prefix_that_matches_several() {
        let text = String::from("tea ten tin");
        let words = {
            let prefix = String::from("te");
            words_starting_with(&text, &prefix)
        };
        assert_eq!(words, vec!["tea", "ten"]);
    }

    #[test_guard::test]
    fn words_are_split_on_unicode_whitespace() {
        assert_eq!(
            words_starting_with("a1\u{a0}a2\u{2003}b a3", "a"),
            vec!["a1", "a2", "a3"]
        );
    }

    #[test_guard::test]
    fn non_breaking_space_is_not_part_of_a_word() {
        assert_eq!(
            words_starting_with("go\u{a0}gopher", "go"),
            vec!["go", "gopher"]
        );
        assert!(words_starting_with("ab\u{a0}cd", "ab\u{a0}").is_empty());
    }
}
