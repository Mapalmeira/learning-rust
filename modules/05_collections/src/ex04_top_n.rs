use std::collections::HashMap;

/// Exercise 4. Returns the `n` most frequent entries of `counts`.
///
/// Sort by count, highest first. Entries with equal counts are sorted alphabetically by word.
/// `sort_by` takes a closure that compares two entries; `Ordering::then_with` breaks ties.
pub fn top_n(counts: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::word_count;

    #[test]
    fn top_n_sorts_by_count_descending() {
        let counts = word_count("b a a c c c");
        assert_eq!(
            top_n(&counts, 3),
            vec![
                ("c".to_string(), 3),
                ("a".to_string(), 2),
                ("b".to_string(), 1)
            ]
        );
    }

    #[test]
    fn top_n_breaks_ties_alphabetically() {
        let counts = word_count("pear apple");
        assert_eq!(
            top_n(&counts, 2),
            vec![("apple".to_string(), 1), ("pear".to_string(), 1)]
        );
    }

    #[test]
    fn top_n_truncates_the_result() {
        let counts = word_count("a a b");
        assert_eq!(top_n(&counts, 1), vec![("a".to_string(), 2)]);
    }
}
