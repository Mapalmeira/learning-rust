use std::collections::HashMap;

/// Exercise 1. Counts how often each word occurs in `text`, ignoring case.
///
/// Words are separated by whitespace. `"The the THE"` gives `{"the": 3}`.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(counts: HashMap<String, usize>) -> Vec<(String, usize)> {
        let mut entries: Vec<_> = counts.into_iter().collect();
        entries.sort();
        entries
    }

    fn entries(pairs: &[(&str, usize)]) -> Vec<(String, usize)> {
        pairs.iter().map(|(w, c)| (w.to_string(), *c)).collect()
    }

    #[test_guard::test]
    fn word_count_ignores_case() {
        let counts = word_count("The the THE");
        assert_eq!(counts.get("the"), Some(&3));
    }

    #[test_guard::test]
    fn word_count_counts_each_word_separately() {
        let counts = word_count("a b a");
        assert_eq!((counts.get("a"), counts.get("b")), (Some(&2), Some(&1)));
    }

    #[test_guard::test]
    fn word_count_of_empty_text() {
        assert!(word_count("").is_empty());
    }

    #[test_guard::test]
    fn word_count_of_whitespace_only_text() {
        assert!(word_count(" \t\n  ").is_empty());
    }

    #[test_guard::test]
    fn word_count_has_one_entry_per_distinct_word() {
        let counts = word_count("b A a B c");
        assert_eq!(sorted(counts), entries(&[("a", 2), ("b", 2), ("c", 1)]));
    }

    #[test_guard::test]
    fn word_count_single_word() {
        assert_eq!(sorted(word_count("Rust")), entries(&[("rust", 1)]));
    }

    #[test_guard::test]
    fn word_count_splits_on_repeated_and_mixed_whitespace() {
        let counts = word_count("  go\t\tgo \n go  ");
        assert_eq!(sorted(counts), entries(&[("go", 3)]));
    }

    #[test_guard::test]
    fn word_count_keeps_punctuation_inside_words() {
        let counts = word_count("hi hi! hi");
        assert_eq!(sorted(counts), entries(&[("hi", 2), ("hi!", 1)]));
    }

    #[test_guard::test]
    fn word_count_ignores_case_of_non_ascii_letters() {
        let counts = word_count("École école");
        assert_eq!(sorted(counts), entries(&[("école", 2)]));
    }
}
