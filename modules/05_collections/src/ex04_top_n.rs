use std::collections::HashMap;

/// Exercise 4. Returns the `n` most frequent entries of `counts`.
///
/// Sort by count, highest first. Entries with equal counts are sorted alphabetically by word.
/// Words are compared as plain text, so an uppercase letter sorts before a lowercase one.
pub fn top_n(counts: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::word_count;

    fn counts_of(pairs: &[(&str, usize)]) -> HashMap<String, usize> {
        pairs.iter().map(|(w, c)| (w.to_string(), *c)).collect()
    }

    fn entries(pairs: &[(&str, usize)]) -> Vec<(String, usize)> {
        pairs.iter().map(|(w, c)| (w.to_string(), *c)).collect()
    }

    #[test_guard::test]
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

    #[test_guard::test]
    fn top_n_breaks_ties_alphabetically() {
        let counts = word_count("pear apple");
        assert_eq!(
            top_n(&counts, 2),
            vec![("apple".to_string(), 1), ("pear".to_string(), 1)]
        );
    }

    #[test_guard::test]
    fn top_n_truncates_the_result() {
        let counts = word_count("a a b");
        assert_eq!(top_n(&counts, 1), vec![("a".to_string(), 2)]);
    }

    #[test_guard::test]
    fn top_n_of_zero_is_empty() {
        let counts = counts_of(&[("a", 2), ("b", 1)]);
        assert_eq!(top_n(&counts, 0), Vec::<(String, usize)>::new());
    }

    #[test_guard::test]
    fn top_n_of_empty_counts_is_empty() {
        assert_eq!(top_n(&HashMap::new(), 3), Vec::<(String, usize)>::new());
    }

    #[test_guard::test]
    fn top_n_larger_than_the_map_returns_everything() {
        let counts = counts_of(&[("a", 1), ("b", 2)]);
        assert_eq!(top_n(&counts, 10), entries(&[("b", 2), ("a", 1)]));
    }

    #[test_guard::test]
    fn top_n_equal_to_the_map_size_returns_everything() {
        let counts = counts_of(&[("a", 1), ("b", 2), ("c", 3)]);
        assert_eq!(top_n(&counts, 3), entries(&[("c", 3), ("b", 2), ("a", 1)]));
    }

    #[test_guard::test]
    fn top_n_cuts_a_tie_alphabetically() {
        let counts = counts_of(&[("d", 2), ("b", 2), ("c", 2), ("a", 2), ("z", 5)]);
        assert_eq!(top_n(&counts, 3), entries(&[("z", 5), ("a", 2), ("b", 2)]));
    }

    #[test_guard::test]
    fn top_n_ties_sort_alphabetically_whatever_the_count_order() {
        let counts = counts_of(&[("b", 3), ("a", 3), ("c", 2), ("a2", 2)]);
        assert_eq!(
            top_n(&counts, 4),
            entries(&[("a", 3), ("b", 3), ("a2", 2), ("c", 2)])
        );
    }

    #[test_guard::test]
    fn top_n_does_not_change_the_counts() {
        let counts = counts_of(&[("a", 1), ("b", 2)]);
        top_n(&counts, 1);
        assert_eq!(counts, counts_of(&[("a", 1), ("b", 2)]));
    }

    #[test_guard::test]
    fn top_n_with_a_zero_count_entry_keeps_it_last() {
        let counts = counts_of(&[("a", 0), ("b", 1)]);
        assert_eq!(top_n(&counts, 2), entries(&[("b", 1), ("a", 0)]));
    }

    #[test_guard::test]
    fn top_n_sorts_uppercase_before_lowercase_on_equal_counts() {
        let counts = counts_of(&[("apple", 1), ("Zebra", 1), ("Banana", 1)]);
        assert_eq!(
            top_n(&counts, 3),
            entries(&[("Banana", 1), ("Zebra", 1), ("apple", 1)])
        );
    }
}
