use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 10. Counts the letters of all `texts` in lower case, one thread per text,
/// with every thread updating one shared `BTreeMap<char, usize>`.
/// Letters of any alphabet count, such as `é`; every other character is ignored.
///
/// Each thread locks the shared map once, not once per letter.
pub fn shared_frequency(texts: Vec<String>) -> BTreeMap<char, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn letters_of_all_texts_are_merged() {
        let counts = shared_frequency(vec!["Ab".to_string(), "a!".to_string()]);
        assert_eq!(
            counts.into_iter().collect::<Vec<_>>(),
            vec![('a', 2), ('b', 1)]
        );
    }

    #[test_guard::test]
    fn no_texts() {
        assert!(shared_frequency(vec![]).is_empty());
    }

    fn count(texts: &[&str]) -> Vec<(char, usize)> {
        let texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        shared_frequency(texts).into_iter().collect()
    }

    #[test_guard::test]
    fn digits_spaces_and_punctuation_are_not_letters() {
        assert_eq!(
            count(&["a1 b2, c3!\t-"]),
            vec![('a', 1), ('b', 1), ('c', 1)]
        );
    }

    #[test_guard::test]
    fn text_without_letters_counts_nothing() {
        assert!(count(&["", "123", " ?! "]).is_empty());
    }

    #[test_guard::test]
    fn upper_and_lower_case_are_the_same_letter() {
        assert_eq!(count(&["aAaA"]), vec![('a', 4)]);
    }

    #[test_guard::test]
    fn non_ascii_letters_are_counted_in_lower_case() {
        assert_eq!(count(&["Éé", "ñÑ"]), vec![('é', 2), ('ñ', 2)]);
    }

    #[test_guard::test]
    fn letters_of_many_texts_are_added_up() {
        let texts = vec!["ab"; 100];
        assert_eq!(count(&texts), vec![('a', 100), ('b', 100)]);
    }

    #[test_guard::test]
    fn repeated_letters_within_one_text_are_all_counted() {
        assert_eq!(count(&["banana"]), vec![('a', 3), ('b', 1), ('n', 2)]);
    }

    #[test_guard::test]
    fn a_single_letter_is_counted_once() {
        assert_eq!(count(&["z"]), vec![('z', 1)]);
    }
}
