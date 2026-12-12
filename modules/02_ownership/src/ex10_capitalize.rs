/// Exercise 10. Takes ownership of `text` and returns it with its first character in upper case.
///
/// Review of exercise 4. The rest of the text stays as it is, and an empty text stays empty.
/// `text.chars()` gives an iterator; its `next()` method returns the first character, if any.
/// `char::to_uppercase` may yield more than one character (`'ß'` becomes `"SS"`), so collect it with `to_string()`.
pub fn capitalize(text: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalize_changes_only_the_first_character() {
        assert_eq!(capitalize(String::from("hello World")), "Hello World");
    }

    #[test]
    fn capitalize_handles_multibyte_characters() {
        assert_eq!(capitalize(String::from("élan")), "Élan");
    }

    #[test]
    fn capitalize_of_empty_text() {
        assert_eq!(capitalize(String::new()), "");
    }
}
