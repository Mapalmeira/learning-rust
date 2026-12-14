/// Exercise 4. Returns the first even number in `numbers`, or `None` when there is none.
pub fn first_even(numbers: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn first_even_skips_odd_numbers() {
        assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
    }

    #[test_guard::test]
    fn first_even_without_even_numbers() {
        assert_eq!(first_even(&[1, 3, 5]), None);
    }

    #[test_guard::test]
    fn first_even_of_empty_slice() {
        assert_eq!(first_even(&[]), None);
    }

    #[test_guard::test]
    fn first_even_returns_the_first_not_the_last() {
        assert_eq!(first_even(&[2, 4, 6]), Some(2));
    }

    #[test_guard::test]
    fn first_even_returns_the_value_not_the_position() {
        assert_eq!(first_even(&[9, 9, 8]), Some(8));
    }

    #[test_guard::test]
    fn first_even_accepts_zero() {
        assert_eq!(first_even(&[1, 0, 2]), Some(0));
    }

    #[test_guard::test]
    fn first_even_treats_negative_numbers_by_parity() {
        assert_eq!(first_even(&[-3, -1, -4, 2]), Some(-4));
        assert_eq!(first_even(&[-3, -1]), None);
    }

    #[test_guard::test]
    fn first_even_at_the_first_and_last_positions() {
        assert_eq!(first_even(&[6, 1]), Some(6));
        assert_eq!(first_even(&[1, 1, 1, 8]), Some(8));
    }

    #[test_guard::test]
    fn first_even_at_the_extremes_of_i32() {
        assert_eq!(first_even(&[i32::MAX]), None);
        assert_eq!(first_even(&[i32::MAX, i32::MIN]), Some(i32::MIN));
    }
}
