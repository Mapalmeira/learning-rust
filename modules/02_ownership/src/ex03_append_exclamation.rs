/// Exercise 3. Appends `!` to the end of `text`, changing the caller's string.
pub fn append_exclamation(text: &mut String) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn append_exclamation(text: &mut String) {
        let mut owned = std::mem::take(text);
        *text = test_guard::bounded(move || {
            super::append_exclamation(&mut owned);
            owned
        });
    }

    #[test]
    fn exclamation_changes_the_callers_string() {
        let mut text = String::from("hi");
        append_exclamation(&mut text);
        assert_eq!(text, "hi!");
    }

    #[test]
    fn exclamation_on_empty_text() {
        let mut text = String::new();
        append_exclamation(&mut text);
        assert_eq!(text, "!");
    }

    #[test]
    fn exclamation_is_added_even_after_another_one() {
        let mut text = String::from("hi!");
        append_exclamation(&mut text);
        assert_eq!(text, "hi!!");
    }

    #[test]
    fn exclamation_keeps_surrounding_whitespace() {
        let mut text = String::from(" hi \n");
        append_exclamation(&mut text);
        assert_eq!(text, " hi \n!");
    }

    #[test]
    fn exclamation_after_multibyte_text() {
        let mut text = String::from("é→😀ß");
        append_exclamation(&mut text);
        assert_eq!(text, "é→😀ß!");
    }

    #[test]
    fn two_calls_add_two_exclamations() {
        let mut text = String::from("a");
        append_exclamation(&mut text);
        append_exclamation(&mut text);
        assert_eq!(text, "a!!");
    }
}
