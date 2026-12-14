use std::collections::HashMap;
use std::hash::Hash;

/// Exercise 15. Counts how often each distinct element occurs in `items`.
pub fn frequencies<T: Eq + Hash + Clone>(items: &[T]) -> HashMap<T, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    enum Suit {
        Hearts,
        Spades,
    }

    #[test_guard::test]
    fn frequencies_of_characters() {
        let counts = frequencies(&['a', 'b', 'a']);
        assert_eq!((counts[&'a'], counts[&'b'], counts.len()), (2, 1, 2));
    }

    #[test_guard::test]
    fn frequencies_of_strings() {
        let words = ["x".to_string(), "y".to_string(), "x".to_string()];
        assert_eq!(frequencies(&words)["x"], 2);
    }

    #[test_guard::test]
    fn frequencies_of_nothing() {
        assert!(frequencies::<i32>(&[]).is_empty());
    }

    #[test_guard::test]
    fn frequencies_of_a_single_element() {
        assert_eq!(frequencies(&[7]), HashMap::from([(7, 1)]));
    }

    #[test_guard::test]
    fn frequencies_of_identical_elements() {
        assert_eq!(frequencies(&[4, 4, 4, 4]), HashMap::from([(4, 4)]));
    }

    #[test_guard::test]
    fn frequencies_of_distinct_elements() {
        assert_eq!(
            frequencies(&[1, 2, 3]),
            HashMap::from([(1, 1), (2, 1), (3, 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_do_not_depend_on_the_position_of_the_elements() {
        assert_eq!(frequencies(&[1, 1, 2, 2, 2]), frequencies(&[2, 1, 2, 1, 2]));
        assert_eq!(
            frequencies(&[1, 1, 2, 2, 2]),
            HashMap::from([(1, 2), (2, 3)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_negative_numbers() {
        assert_eq!(
            frequencies(&[-1, 1, -1, 0]),
            HashMap::from([(-1, 2), (1, 1), (0, 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_string_slices_are_case_sensitive() {
        assert_eq!(
            frequencies(&["Go", "go", "Go"]),
            HashMap::from([("Go", 2), ("go", 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_the_empty_string() {
        assert_eq!(
            frequencies(&["", "a", ""]),
            HashMap::from([("", 2), ("a", 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_chars_beyond_ascii() {
        assert_eq!(
            frequencies(&['é', 'e', 'é', '日']),
            HashMap::from([('é', 2), ('e', 1), ('日', 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_tuples_and_booleans() {
        assert_eq!(
            frequencies(&[(1, 'a'), (1, 'b'), (1, 'a')]),
            HashMap::from([((1, 'a'), 2), ((1, 'b'), 1)])
        );
        assert_eq!(
            frequencies(&[true, false, true]),
            HashMap::from([(true, 2), (false, 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_a_user_defined_type() {
        let cards = [Suit::Hearts, Suit::Spades, Suit::Hearts];
        assert_eq!(
            frequencies(&cards),
            HashMap::from([(Suit::Hearts, 2), (Suit::Spades, 1)])
        );
    }

    #[test_guard::test]
    fn frequencies_of_a_long_slice() {
        let items: Vec<u32> = (0..1000).map(|n| n % 7).collect();
        let counts = frequencies(&items);
        assert_eq!(counts.len(), 7);
        assert_eq!(counts.values().sum::<usize>(), 1000);
        assert_eq!(counts[&0], 143);
        assert_eq!(counts[&6], 142);
    }

    #[test_guard::test]
    fn frequencies_do_not_consume_the_input() {
        let words = vec!["a".to_string(), "b".to_string()];
        frequencies(&words);
        assert_eq!(words.len(), 2);
    }
}
