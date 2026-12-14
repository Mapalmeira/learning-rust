/// Exercise 5. Returns `true` when `a` and `b` contain the same letters, ignoring case, spaces and punctuation.
///
/// `"Dormitory"` and `"dirty room!"` are anagrams. Only letters count: digits are ignored like punctuation.
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn anagram_ignores_case_spaces_and_punctuation() {
        assert!(is_anagram("Dormitory", "dirty room!"));
    }

    #[test_guard::test]
    fn different_letters_are_not_anagrams() {
        assert!(!is_anagram("rust", "rusty"));
    }

    #[test_guard::test]
    fn same_letters_with_different_counts_are_not_anagrams() {
        assert!(!is_anagram("aab", "abb"));
    }

    #[test_guard::test]
    fn a_repeated_letter_is_not_an_anagram_of_a_single_one() {
        assert!(!is_anagram("aa", "a"));
    }

    #[test_guard::test]
    fn a_word_is_an_anagram_of_itself() {
        assert!(is_anagram("level", "level"));
    }

    #[test_guard::test]
    fn single_letters_compare_ignoring_case() {
        assert_eq!((is_anagram("a", "A"), is_anagram("a", "b")), (true, false));
    }

    #[test_guard::test]
    fn anagram_of_a_reversed_word() {
        assert!(is_anagram("stressed", "desserts"));
    }

    #[test_guard::test]
    fn anagram_with_only_spaces_and_punctuation_differing() {
        assert!(is_anagram("a gentleman", "elegant man"));
        assert!(is_anagram("Eleven plus two!", "Twelve, plus one"));
    }

    #[test_guard::test]
    fn the_first_letter_and_the_last_letter_count() {
        assert!(!is_anagram("abc", "bcd"));
        assert!(!is_anagram("abcd", "abce"));
    }

    #[test_guard::test]
    fn non_ascii_letters_are_compared_ignoring_case() {
        assert!(is_anagram("Éa", "aé"));
        assert!(!is_anagram("éa", "ea"));
        assert!(!is_anagram("éa", "a"));
    }

    #[test_guard::test]
    fn digits_are_ignored_like_punctuation() {
        assert!(is_anagram("a1", "a"));
    }

    #[test_guard::test]
    fn different_digits_do_not_matter() {
        assert!(is_anagram("a1", "a2"));
    }

    #[test_guard::test]
    fn digits_do_not_make_different_letters_anagrams() {
        assert!(!is_anagram("a1b", "a1c"));
    }

    #[test_guard::test]
    fn text_with_only_digits_has_no_letters_to_compare() {
        assert!(is_anagram("123", "!?"));
        assert!(!is_anagram("123", "a"));
    }
}
