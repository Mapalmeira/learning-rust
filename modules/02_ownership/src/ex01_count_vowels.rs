/// Exercise 1. Counts the vowels `a e i o u` in `text`, in either case.
pub fn count_vowels(text: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_vowels(text: &str) -> usize {
        let text = text.to_owned();
        test_guard::bounded(move || super::count_vowels(&text))
    }

    #[test]
    fn vowels_are_counted_in_both_cases() {
        assert_eq!(count_vowels("Rust Is Awesome"), 6);
    }

    #[test]
    fn vowels_of_empty_text() {
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn vowels_ignore_consonants() {
        assert_eq!(count_vowels("rhythm"), 0);
    }

    #[test]
    fn each_vowel_is_counted_in_lower_and_upper_case() {
        for vowel in ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'] {
            assert_eq!(count_vowels(&vowel.to_string()), 1, "vowel {vowel:?}");
        }
    }

    #[test]
    fn repeated_vowels_are_all_counted() {
        assert_eq!(count_vowels("aaEEiiOOuu"), 10);
    }

    #[test]
    fn y_is_not_a_vowel() {
        assert_eq!(count_vowels("yY"), 0);
    }

    #[test]
    fn whitespace_and_punctuation_are_not_vowels() {
        assert_eq!(count_vowels(" \t\n.,!?"), 0);
    }

    #[test]
    fn vowels_around_multibyte_characters_are_counted_once_each() {
        assert_eq!(count_vowels("a→e😀Oß"), 3);
    }

    #[test]
    fn accented_letters_are_not_counted() {
        assert_eq!(count_vowels("éàüõ"), 0);
    }
}
