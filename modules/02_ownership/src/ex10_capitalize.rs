/// Exercise 10. Takes ownership of `text` and returns it with its first character in upper case.
///
/// The rest of the text stays as it is, and an empty text stays empty.
/// A character whose upper case has several characters is replaced by all of them (`'ß'` becomes `"SS"`).
pub fn capitalize(text: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn capitalize_changes_only_the_first_character() {
        assert_eq!(capitalize(String::from("hello World")), "Hello World");
    }

    #[test_guard::test]
    fn capitalize_handles_multibyte_characters() {
        assert_eq!(capitalize(String::from("élan")), "Élan");
    }

    #[test_guard::test]
    fn capitalize_of_empty_text() {
        assert_eq!(capitalize(String::new()), "");
    }

    #[test_guard::test]
    fn capitalize_of_a_single_letter() {
        assert_eq!(capitalize(String::from("a")), "A");
    }

    #[test_guard::test]
    fn capitalize_keeps_a_text_that_is_already_capitalized() {
        assert_eq!(capitalize(String::from("Hello")), "Hello");
    }

    #[test_guard::test]
    fn capitalize_does_not_lower_the_rest() {
        assert_eq!(capitalize(String::from("hELLO wORLD")), "HELLO wORLD");
    }

    #[test_guard::test]
    fn capitalize_keeps_a_text_that_starts_with_a_digit() {
        assert_eq!(capitalize(String::from("1abc")), "1abc");
    }

    #[test_guard::test]
    fn capitalize_does_not_skip_a_leading_space() {
        assert_eq!(capitalize(String::from(" abc")), " abc");
    }

    #[test_guard::test]
    fn capitalize_expands_a_first_character_with_a_longer_upper_case() {
        assert_eq!(capitalize(String::from("ßa")), "SSa");
    }

    #[test_guard::test]
    fn capitalize_of_a_single_sharp_s() {
        assert_eq!(capitalize(String::from("ß")), "SS");
    }

    #[test_guard::test]
    fn capitalize_keeps_a_sharp_s_that_is_not_first() {
        assert_eq!(capitalize(String::from("aß")), "Aß");
    }

    #[test_guard::test]
    fn capitalize_keeps_a_first_character_without_upper_case() {
        assert_eq!(capitalize(String::from("😀ab")), "😀ab");
        assert_eq!(capitalize(String::from("→ab")), "→ab");
    }

    #[test_guard::test]
    fn capitalize_keeps_multibyte_characters_after_the_first() {
        assert_eq!(capitalize(String::from("aé→😀")), "Aé→😀");
    }

    #[test_guard::test]
    fn capitalize_of_a_non_latin_letter() {
        assert_eq!(capitalize(String::from("привет мир")), "Привет мир");
    }
}
