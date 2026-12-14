/// Exercise 4. Takes ownership of `text` and returns it in upper case.
///
/// A character whose upper case has several characters is replaced by all of them (`'ß'` becomes `"SS"`).
pub fn shout(text: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn shout_returns_upper_case() {
        assert_eq!(shout(String::from("hi there")), "HI THERE");
    }

    #[test_guard::test]
    fn shout_of_empty_text() {
        assert_eq!(shout(String::new()), "");
    }

    #[test_guard::test]
    fn shout_keeps_text_that_is_already_upper_case() {
        assert_eq!(shout(String::from("HELLO")), "HELLO");
    }

    #[test_guard::test]
    fn shout_converts_mixed_case() {
        assert_eq!(shout(String::from("hElLo")), "HELLO");
    }

    #[test_guard::test]
    fn shout_keeps_digits_punctuation_and_whitespace() {
        assert_eq!(shout(String::from(" a1-b\t\n.c ")), " A1-B\t\n.C ");
    }

    #[test_guard::test]
    fn shout_converts_accented_letters() {
        assert_eq!(shout(String::from("élan ñandú")), "ÉLAN ÑANDÚ");
    }

    #[test_guard::test]
    fn shout_keeps_symbols_and_emoji() {
        assert_eq!(shout(String::from("a→😀b")), "A→😀B");
    }

    #[test_guard::test]
    fn shout_converts_non_latin_alphabets() {
        assert_eq!(shout(String::from("привет")), "ПРИВЕТ");
    }

    #[test_guard::test]
    fn shout_expands_a_character_with_a_longer_upper_case() {
        assert_eq!(shout(String::from("ß")), "SS");
    }

    #[test_guard::test]
    fn shout_expands_the_sharp_s_inside_a_word() {
        assert_eq!(shout(String::from("straße")), "STRASSE");
    }

    #[test_guard::test]
    fn shout_expands_every_sharp_s() {
        assert_eq!(shout(String::from("ßaß")), "SSASS");
    }
}
