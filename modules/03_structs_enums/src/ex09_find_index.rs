/// Exercise 9. Returns the position of the first element of `numbers` equal to `target`,
/// or `None` when no element is.
pub fn find_index(numbers: &[i32], target: i32) -> Option<usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn find_index_of_a_present_value() {
        assert_eq!(find_index(&[5, 7, 9], 9), Some(2));
    }

    #[test_guard::test]
    fn find_index_returns_the_first_match() {
        assert_eq!(find_index(&[1, 2, 1], 1), Some(0));
    }

    #[test_guard::test]
    fn find_index_of_a_missing_value() {
        assert_eq!(find_index(&[1, 2, 3], 4), None);
    }

    #[test_guard::test]
    fn find_index_in_an_empty_slice() {
        assert_eq!(find_index(&[], 0), None);
    }

    #[test_guard::test]
    fn find_index_of_the_only_element() {
        assert_eq!(find_index(&[4], 4), Some(0));
        assert_eq!(find_index(&[4], 5), None);
    }

    #[test_guard::test]
    fn find_index_at_the_last_position() {
        assert_eq!(find_index(&[1, 2, 3, 4], 4), Some(3));
    }

    #[test_guard::test]
    fn find_index_with_repeated_values_at_the_end() {
        assert_eq!(find_index(&[0, 7, 7, 7], 7), Some(1));
    }

    #[test_guard::test]
    fn find_index_of_zero_and_negative_targets() {
        assert_eq!(find_index(&[3, 0, -2], 0), Some(1));
        assert_eq!(find_index(&[3, 0, -2], -2), Some(2));
    }

    #[test_guard::test]
    fn find_index_does_not_match_the_absolute_value() {
        assert_eq!(find_index(&[-5, 5], 5), Some(1));
    }

    #[test_guard::test]
    fn find_index_at_the_extremes_of_i32() {
        assert_eq!(find_index(&[i32::MAX, i32::MIN], i32::MIN), Some(1));
        assert_eq!(find_index(&[i32::MAX, i32::MIN], i32::MAX), Some(0));
    }
}
