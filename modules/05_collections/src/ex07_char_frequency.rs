use std::collections::BTreeMap;

/// Exercise 7. Counts the letters of `text`, in lower case, ignoring every other character.
///
/// `"Hello!"` gives `{'e': 1, 'h': 1, 'l': 2, 'o': 1}`. A `BTreeMap` keeps the letters in order.
/// Review of exercise 1: the `entry` API, now with `char` keys. `char::is_alphabetic` filters the letters.
pub fn char_frequency(text: &str) -> BTreeMap<char, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_counted_in_lower_case() {
        let counts = char_frequency("Hello!");
        assert_eq!(
            counts.into_iter().collect::<Vec<_>>(),
            vec![('e', 1), ('h', 1), ('l', 2), ('o', 1)]
        );
    }

    #[test]
    fn digits_and_spaces_are_ignored() {
        assert!(char_frequency("1 2 3 !?").is_empty());
    }
}
