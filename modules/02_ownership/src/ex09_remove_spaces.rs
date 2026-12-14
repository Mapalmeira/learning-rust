/// Exercise 9. Removes every space from `text`, changing the caller's string.
///
/// Only the space character `' '` is removed; tabs and newlines stay.
pub fn remove_spaces(text: &mut String) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remove_spaces(text: &mut String) {
        let mut owned = std::mem::take(text);
        *text = test_guard::bounded(move || {
            super::remove_spaces(&mut owned);
            owned
        });
    }

    #[test]
    fn spaces_are_removed_everywhere() {
        let mut text = String::from(" a b  c ");
        remove_spaces(&mut text);
        assert_eq!(text, "abc");
    }

    #[test]
    fn text_without_spaces_is_unchanged() {
        let mut text = String::from("rust");
        remove_spaces(&mut text);
        assert_eq!(text, "rust");
    }

    #[test]
    fn removing_spaces_from_empty_text() {
        let mut text = String::new();
        remove_spaces(&mut text);
        assert_eq!(text, "");
    }

    #[test]
    fn a_text_of_only_spaces_becomes_empty() {
        let mut text = String::from("     ");
        remove_spaces(&mut text);
        assert_eq!(text, "");
    }

    #[test]
    fn a_single_space_becomes_empty() {
        let mut text = String::from(" ");
        remove_spaces(&mut text);
        assert_eq!(text, "");
    }

    #[test]
    fn leading_and_trailing_spaces_are_removed() {
        let mut text = String::from("   ab   ");
        remove_spaces(&mut text);
        assert_eq!(text, "ab");
    }

    #[test]
    fn inner_spaces_are_removed() {
        let mut text = String::from("a b");
        remove_spaces(&mut text);
        assert_eq!(text, "ab");
    }

    #[test]
    fn only_spaces_are_removed() {
        let mut text = String::from("a\tb\nc d");
        remove_spaces(&mut text);
        assert_eq!(text, "a\tb\ncd");
    }

    #[test]
    fn leading_and_trailing_tabs_and_newlines_are_kept() {
        let mut text = String::from("\t a \n");
        remove_spaces(&mut text);
        assert_eq!(text, "\ta\n");
    }

    #[test]
    fn a_non_breaking_space_is_not_a_space() {
        let mut text = String::from("a\u{a0}b c");
        remove_spaces(&mut text);
        assert_eq!(text, "a\u{a0}bc");
    }

    #[test]
    fn spaces_between_multibyte_characters_are_removed() {
        let mut text = String::from("é → 😀 ß");
        remove_spaces(&mut text);
        assert_eq!(text, "é→😀ß");
    }

    #[test]
    fn removing_spaces_twice_changes_nothing_more() {
        let mut text = String::from("a b c");
        remove_spaces(&mut text);
        remove_spaces(&mut text);
        assert_eq!(text, "abc");
    }
}
