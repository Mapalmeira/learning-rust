//! Module 5: collections, iterators and closures.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p collections`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::collections::{BTreeMap, HashMap};

/// Exercise 1. Counts how often each word occurs in `text`, ignoring case.
///
/// Words are separated by whitespace. `"The the THE"` gives `{"the": 3}`.
/// The `entry` method of `HashMap` inserts a missing key and returns a handle to the value.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Exercise 2. Returns the squares of the even numbers in `numbers`, in their original order.
///
/// Solve it with an iterator chain: `iter`, `filter`, `map` and `collect`.
pub fn squares_of_evens(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

/// Exercise 3. Groups `words` by their number of characters.
///
/// Words of one group keep their original order. A `BTreeMap` keeps its keys sorted,
/// which makes the output deterministic.
pub fn group_by_length(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

/// Exercise 4. Returns the `n` most frequent entries of `counts`.
///
/// Sort by count, highest first. Entries with equal counts are sorted alphabetically by word.
/// `sort_by` takes a closure that compares two entries; `Ordering::then_with` breaks ties.
pub fn top_n(counts: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    todo!()
}

/// Exercise 5. Returns `true` when `a` and `b` contain the same letters, ignoring case, spaces and punctuation.
///
/// `"Dormitory"` and `"dirty room!"` are anagrams.
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

/// Exercise 6a. Returns a closure that adds `amount` to its argument.
///
/// The closure captures `amount`. Because it is returned, it must take ownership of it with `move`.
pub fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}

/// Exercise 6b. Applies `f` to `x`, then applies `f` again to the result.
pub fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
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

    #[test]
    fn squares_keep_only_even_numbers() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
    }

    #[test]
    fn squares_of_odd_numbers_only() {
        assert_eq!(squares_of_evens(&[1, 3]), Vec::<i32>::new());
    }

    #[test]
    fn grouping_collects_words_of_equal_length() {
        let groups = group_by_length(&["to", "be", "or", "not"]);
        assert_eq!(groups[&2], vec!["to", "be", "or"]);
    }

    #[test]
    fn grouping_orders_keys_ascending() {
        let groups = group_by_length(&["abc", "a", "ab"]);
        assert_eq!(groups.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn grouping_counts_characters_not_bytes() {
        let groups = group_by_length(&["añb"]);
        assert!(groups.contains_key(&3));
    }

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

    #[test]
    fn anagram_ignores_case_spaces_and_punctuation() {
        assert!(is_anagram("Dormitory", "dirty room!"));
    }

    #[test]
    fn different_letters_are_not_anagrams() {
        assert!(!is_anagram("rust", "rusty"));
    }

    #[test]
    fn adder_adds_its_amount() {
        assert_eq!(make_adder(5)(10), 15);
    }

    #[test]
    fn apply_twice_with_a_closure() {
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
    }

    #[test]
    fn apply_twice_with_a_returned_closure() {
        assert_eq!(apply_twice(make_adder(4), 0), 8);
    }
}
