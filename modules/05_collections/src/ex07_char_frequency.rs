use std::collections::BTreeMap;

/// Exercise 7. Counts the letters of `text`, in lower case, ignoring every other character.
///
/// `"Hello!"` gives `{'e': 1, 'h': 1, 'l': 2, 'o': 1}`. Letters of any alphabet count, such as `é`.
pub fn char_frequency(text: &str) -> BTreeMap<char, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(counts: BTreeMap<char, usize>) -> Vec<(char, usize)> {
        counts.into_iter().collect()
    }

    #[test_guard::test]
    fn letters_are_counted_in_lower_case() {
        let counts = char_frequency("Hello!");
        assert_eq!(
            counts.into_iter().collect::<Vec<_>>(),
            vec![('e', 1), ('h', 1), ('l', 2), ('o', 1)]
        );
    }

    #[test_guard::test]
    fn digits_and_spaces_are_ignored() {
        assert!(char_frequency("1 2 3 !?").is_empty());
    }

    #[test_guard::test]
    fn empty_text_has_no_letters() {
        assert!(char_frequency("").is_empty());
    }

    #[test_guard::test]
    fn upper_and_lower_case_of_a_letter_are_one_entry() {
        assert_eq!(pairs(char_frequency("aAaA")), vec![('a', 4)]);
    }

    #[test_guard::test]
    fn single_letter() {
        assert_eq!(pairs(char_frequency("Z")), vec![('z', 1)]);
    }

    #[test_guard::test]
    fn keys_are_in_alphabetical_order() {
        assert_eq!(
            pairs(char_frequency("cab")),
            vec![('a', 1), ('b', 1), ('c', 1)]
        );
    }

    #[test_guard::test]
    fn letters_next_to_digits_and_punctuation_are_counted() {
        assert_eq!(pairs(char_frequency("a1b2-a_b.")), vec![('a', 2), ('b', 2)]);
    }

    #[test_guard::test]
    fn non_ascii_letters_are_counted_in_lower_case() {
        assert_eq!(pairs(char_frequency("Éé ñ")), vec![('é', 2), ('ñ', 1)]);
    }

    #[test_guard::test]
    fn counts_of_a_long_text_are_exact() {
        let text = "ab".repeat(1000);
        assert_eq!(pairs(char_frequency(&text)), vec![('a', 1000), ('b', 1000)]);
    }
}
