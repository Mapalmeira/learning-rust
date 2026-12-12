use std::collections::HashMap;

/// Exercise 1. Counts how often each word occurs in `text`, ignoring case.
///
/// Words are separated by whitespace. `"The the THE"` gives `{"the": 3}`.
/// The `entry` method of `HashMap` inserts a missing key and returns a handle to the value.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_ignores_case() {
        let counts = word_count("The the THE");
        assert_eq!(counts.get("the"), Some(&3));
    }

    #[test]
    fn word_count_counts_each_word_separately() {
        let counts = word_count("a b a");
        assert_eq!((counts.get("a"), counts.get("b")), (Some(&2), Some(&1)));
    }

    #[test]
    fn word_count_of_empty_text() {
        assert!(word_count("").is_empty());
    }
}
