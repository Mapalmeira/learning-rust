/// Exercise 10. Returns the longest common prefix of `a` and `b`, as a slice of `a`.
///
/// Characters are compared, not bytes. The result must stay valid after `b` is gone.
pub fn common_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn common_prefix_of_two_words() {
        assert_eq!(common_prefix("interstellar", "internet"), "inter");
    }

    #[test_guard::test]
    fn one_word_is_a_prefix_of_the_other() {
        assert_eq!(
            (
                common_prefix("rust", "rustacean"),
                common_prefix("rustacean", "rust")
            ),
            ("rust", "rust")
        );
    }

    #[test_guard::test]
    fn no_common_prefix() {
        assert_eq!(common_prefix("abc", "xyz"), "");
    }

    #[test_guard::test]
    fn prefix_with_multibyte_characters() {
        assert_eq!(common_prefix("ação", "açúcar"), "aç");
    }

    #[test_guard::test]
    fn prefix_outlives_the_second_text() {
        let a = String::from("prefix-a");
        let prefix = {
            let b = String::from("prefix-b");
            common_prefix(&a, &b)
        };
        assert_eq!(prefix, "prefix-");
    }

    #[test_guard::test]
    fn identical_strings_share_everything() {
        assert_eq!(common_prefix("same", "same"), "same");
    }

    #[test_guard::test]
    fn empty_strings_have_an_empty_prefix() {
        assert_eq!(common_prefix("", "abc"), "");
        assert_eq!(common_prefix("abc", ""), "");
        assert_eq!(common_prefix("", ""), "");
    }

    #[test_guard::test]
    fn the_prefix_may_be_a_single_character() {
        assert_eq!(common_prefix("abc", "axy"), "a");
    }

    #[test_guard::test]
    fn only_the_leading_run_counts() {
        assert_eq!(common_prefix("abXcd", "abYcd"), "ab");
    }

    #[test_guard::test]
    fn comparison_is_case_sensitive() {
        assert_eq!(common_prefix("Rust", "rust"), "");
    }

    #[test_guard::test]
    fn characters_with_the_same_first_byte_are_different() {
        // 'é' is C3 A9 and 'è' is C3 A8.
        assert_eq!(common_prefix("éa", "èa"), "");
        assert_eq!(common_prefix("aé", "aè"), "a");
    }

    #[test_guard::test]
    fn a_shared_multibyte_prefix_is_kept_whole() {
        assert_eq!(common_prefix("→→x", "→→y"), "→→");
        assert_eq!(common_prefix("🦀🦀", "🦀🦀🦀"), "🦀🦀");
    }

    #[test_guard::test]
    fn a_multibyte_character_against_ascii() {
        assert_eq!(common_prefix("é", "e"), "");
        assert_eq!(common_prefix("e", "é"), "");
    }

    #[test_guard::test]
    fn a_combining_accent_is_a_separate_character() {
        assert_eq!(common_prefix("e\u{301}x", "ey"), "e");
    }

    #[test_guard::test]
    fn the_prefix_is_a_slice_of_the_first_text() {
        let a = String::from("héllo");
        let b = String::from("hélium");
        let prefix = common_prefix(&a, &b);
        assert_eq!(prefix, "hél");
        assert_eq!(prefix.as_ptr(), a.as_ptr());
    }

    #[test_guard::test]
    fn the_prefix_is_the_whole_first_text_when_it_is_a_prefix_of_the_second() {
        let a = "ab";
        assert!(std::ptr::eq(common_prefix(a, "abc"), a));
    }
}
