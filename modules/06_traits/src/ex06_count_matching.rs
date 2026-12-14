/// Exercise 6. Counts how many elements of `items` are equal to `target`.
pub fn count_matching<T: PartialEq>(items: &[T], target: &T) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deliberately neither `Clone` nor `Copy`.
    #[derive(Debug, PartialEq)]
    enum Color {
        Red,
        Green,
    }

    #[test_guard::test]
    fn count_matching_integers() {
        assert_eq!(count_matching(&[1, 2, 1, 1], &1), 3);
    }

    #[test_guard::test]
    fn count_matching_strings() {
        let words = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        assert_eq!(count_matching(&words, &"a".to_string()), 2);
    }

    #[test_guard::test]
    fn count_matching_in_empty_slice() {
        assert_eq!(count_matching::<char>(&[], &'x'), 0);
    }

    #[test_guard::test]
    fn count_matching_when_the_target_is_absent() {
        assert_eq!(count_matching(&[1, 2, 3], &4), 0);
    }

    #[test_guard::test]
    fn count_matching_when_every_element_matches() {
        assert_eq!(count_matching(&[5, 5, 5, 5], &5), 4);
    }

    #[test_guard::test]
    fn count_matching_in_a_single_element_slice() {
        assert_eq!(count_matching(&[8], &8), 1);
        assert_eq!(count_matching(&[8], &9), 0);
    }

    #[test_guard::test]
    fn count_matching_counts_the_first_and_the_last_element() {
        assert_eq!(count_matching(&[7, 1, 2, 7], &7), 2);
    }

    #[test_guard::test]
    fn count_matching_counts_adjacent_matches_separately() {
        assert_eq!(count_matching(&['a', 'a', 'b', 'a', 'a'], &'a'), 4);
    }

    #[test_guard::test]
    fn count_matching_does_not_count_other_values() {
        assert_eq!(count_matching(&[1, 2, 1, 3, 1], &2), 1);
    }

    #[test_guard::test]
    fn count_matching_floats() {
        assert_eq!(count_matching(&[0.5, 1.5, 0.5], &0.5), 2);
    }

    #[test_guard::test]
    fn count_matching_chars_beyond_ascii() {
        assert_eq!(count_matching(&['é', 'e', 'é'], &'é'), 2);
    }

    #[test_guard::test]
    fn count_matching_string_slices_is_case_sensitive() {
        assert_eq!(count_matching(&["Go", "go", "Go"], &"Go"), 2);
    }

    #[test_guard::test]
    fn count_matching_in_a_long_slice() {
        let items: Vec<u32> = (0..1000).map(|n| n % 10).collect();
        assert_eq!(count_matching(&items, &3), 100);
    }

    #[test_guard::test]
    fn count_matching_values_that_cannot_be_cloned() {
        let colors = [Color::Red, Color::Green, Color::Red];
        assert_eq!(count_matching(&colors, &Color::Red), 2);
        assert_eq!(count_matching(&colors, &Color::Green), 1);
    }
}
