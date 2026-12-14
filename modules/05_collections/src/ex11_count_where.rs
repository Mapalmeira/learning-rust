/// Exercise 11. Counts the numbers of `numbers` for which `predicate` returns `true`.
pub fn count_where(numbers: &[i32], predicate: impl Fn(i32) -> bool) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn count_even_numbers() {
        assert_eq!(count_where(&[1, 2, 3, 4], |n| n % 2 == 0), 2);
    }

    #[test_guard::test]
    fn count_with_a_captured_threshold() {
        let threshold = 10;
        assert_eq!(count_where(&[5, 10, 15, 20], |n| n > threshold), 2);
    }

    #[test_guard::test]
    fn count_in_empty_slice() {
        assert_eq!(count_where(&[], |_| true), 0);
    }

    #[test_guard::test]
    fn count_when_every_number_matches() {
        assert_eq!(count_where(&[1, 2, 3], |_| true), 3);
    }

    #[test_guard::test]
    fn count_when_no_number_matches() {
        assert_eq!(count_where(&[1, 2, 3], |_| false), 0);
    }

    #[test_guard::test]
    fn count_includes_the_first_number() {
        assert_eq!(count_where(&[1, 0, 0], |n| n == 1), 1);
    }

    #[test_guard::test]
    fn count_includes_the_last_number() {
        assert_eq!(count_where(&[0, 0, 1], |n| n == 1), 1);
    }

    #[test_guard::test]
    fn count_counts_every_match_not_just_the_first() {
        assert_eq!(count_where(&[1, 1, 0, 1, 1], |n| n == 1), 4);
    }

    #[test_guard::test]
    fn count_counts_duplicates() {
        assert_eq!(count_where(&[7, 7, 7], |n| n == 7), 3);
    }

    #[test_guard::test]
    fn count_with_negative_numbers() {
        assert_eq!(count_where(&[-3, -1, 0, 2], |n| n < 0), 2);
    }

    #[test_guard::test]
    fn count_single_number() {
        assert_eq!(
            (count_where(&[4], |n| n == 4), count_where(&[4], |n| n == 5)),
            (1, 0)
        );
    }

    #[test_guard::test]
    fn count_tests_the_number_not_its_position() {
        assert_eq!(count_where(&[10, 20, 30], |n| n >= 20), 2);
    }

    #[test_guard::test]
    fn count_with_extreme_values() {
        assert_eq!(
            count_where(&[i32::MIN, 0, i32::MAX], |n| n == i32::MIN || n == i32::MAX),
            2
        );
    }
}
