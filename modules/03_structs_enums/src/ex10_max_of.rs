/// Exercise 10. Returns the largest number of `numbers`, or `None` when the slice is empty.
pub fn max_of(numbers: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn max_of_mixed_numbers() {
        assert_eq!(max_of(&[3, -1, 8, 2]), Some(8));
    }

    #[test_guard::test]
    fn max_of_negative_numbers() {
        assert_eq!(max_of(&[-3, -1, -8]), Some(-1));
    }

    #[test_guard::test]
    fn max_of_empty_slice() {
        assert_eq!(max_of(&[]), None);
    }

    #[test_guard::test]
    fn max_of_a_single_number() {
        assert_eq!(max_of(&[-4]), Some(-4));
    }

    #[test_guard::test]
    fn max_at_the_first_position() {
        assert_eq!(max_of(&[9, 1, 2]), Some(9));
    }

    #[test_guard::test]
    fn max_at_the_last_position() {
        assert_eq!(max_of(&[1, 2, 9]), Some(9));
    }

    #[test_guard::test]
    fn max_of_repeated_numbers() {
        assert_eq!(max_of(&[5, 5, 5]), Some(5));
        assert_eq!(max_of(&[1, 5, 5, 2]), Some(5));
    }

    #[test_guard::test]
    fn max_of_numbers_that_include_zero() {
        assert_eq!(max_of(&[-2, 0, -7]), Some(0));
        assert_eq!(max_of(&[0, 0]), Some(0));
    }

    #[test_guard::test]
    fn max_is_the_largest_value_not_the_largest_magnitude() {
        assert_eq!(max_of(&[-10, 3]), Some(3));
    }

    #[test_guard::test]
    fn max_at_the_extremes_of_i32() {
        assert_eq!(max_of(&[i32::MIN]), Some(i32::MIN));
        assert_eq!(max_of(&[i32::MIN, i32::MAX, 0]), Some(i32::MAX));
        assert_eq!(max_of(&[i32::MIN, i32::MIN + 1]), Some(i32::MIN + 1));
    }
}
