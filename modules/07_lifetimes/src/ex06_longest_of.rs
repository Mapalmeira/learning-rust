/// Exercise 6. Returns the longest of `words` (the first one on a tie), or `None` when there are none. Length is measured in bytes.
///
/// The result must stay valid after the slice `words` itself is gone.
pub fn longest_of<'a>(words: &[&'a str]) -> Option<&'a str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn longest_of_several_words() {
        assert_eq!(longest_of(&["a", "abc", "ab"]), Some("abc"));
    }

    #[test_guard::test]
    fn longest_of_prefers_the_first_on_a_tie() {
        let words = ["ab", "cd"];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[0]));
    }

    #[test_guard::test]
    fn longest_of_nothing() {
        assert_eq!(longest_of(&[]), None);
    }

    #[test_guard::test]
    fn result_outlives_the_slice() {
        let text = String::from("short longest mid");
        let result = {
            let words: Vec<&str> = text.split(' ').collect();
            longest_of(&words)
        };
        assert_eq!(result, Some("longest"));
    }

    #[test_guard::test]
    fn longest_of_a_single_word() {
        assert_eq!(longest_of(&["only"]), Some("only"));
    }

    #[test_guard::test]
    fn longest_of_a_single_empty_word() {
        assert_eq!(longest_of(&[""]), Some(""));
    }

    #[test_guard::test]
    fn longest_of_when_the_first_is_longest() {
        assert_eq!(longest_of(&["abc", "a", "ab"]), Some("abc"));
    }

    #[test_guard::test]
    fn longest_of_when_the_last_is_longest() {
        assert_eq!(longest_of(&["a", "ab", "abc"]), Some("abc"));
    }

    #[test_guard::test]
    fn longest_of_a_tie_in_the_middle_keeps_the_earlier_one() {
        let words = ["a", "bb", "cc", "d"];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[1]));
    }

    #[test_guard::test]
    fn longest_of_a_tie_with_the_last_keeps_the_earlier_one() {
        let words = ["abc", "x", "def"];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[0]));
    }

    #[test_guard::test]
    fn longest_of_all_empty_words_is_the_first() {
        let words = ["", "", ""];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[0]));
    }

    #[test_guard::test]
    fn longest_of_measures_bytes_not_characters() {
        assert_eq!(longest_of(&["abc", "é→", "ab"]), Some("é→"));
        assert_eq!(longest_of(&["é", "a"]), Some("é"));
        let words = ["cd", "é"];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[0]));
    }

    #[test_guard::test]
    fn longest_of_returns_the_original_slice_not_a_copy() {
        let text = String::from("aa bbb c");
        let words: Vec<&str> = text.split(' ').collect();
        let result = longest_of(&words).unwrap();
        assert_eq!(result.as_ptr() as usize, text.as_ptr() as usize + 3);
    }
}
