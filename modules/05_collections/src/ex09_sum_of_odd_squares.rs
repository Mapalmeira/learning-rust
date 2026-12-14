/// Exercise 9. Adds up the squares of the odd numbers of `numbers`. Negative odd numbers count too.
///
/// The sum fits in an `i64`. Solve it with a single iterator chain.
pub fn sum_of_odd_squares(numbers: &[i64]) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn odd_squares_are_added() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 3, 4]), 10);
    }

    #[test_guard::test]
    fn negative_odd_numbers_count() {
        assert_eq!(sum_of_odd_squares(&[-3, -2]), 9);
    }

    #[test_guard::test]
    fn no_odd_numbers_sum_to_zero() {
        assert_eq!(sum_of_odd_squares(&[2, 4]), 0);
    }

    #[test_guard::test]
    fn empty_slice_sums_to_zero() {
        assert_eq!(sum_of_odd_squares(&[]), 0);
    }

    #[test_guard::test]
    fn a_single_odd_number() {
        assert_eq!(sum_of_odd_squares(&[7]), 49);
    }

    #[test_guard::test]
    fn minus_one_counts_as_odd() {
        assert_eq!(sum_of_odd_squares(&[-1]), 1);
    }

    #[test_guard::test]
    fn zero_is_not_odd_and_adds_nothing() {
        assert_eq!(sum_of_odd_squares(&[0, 1]), 1);
    }

    #[test_guard::test]
    fn the_squares_are_added_not_the_numbers_squared_together() {
        assert_eq!(sum_of_odd_squares(&[1, 3, 5]), 35);
    }

    #[test_guard::test]
    fn equal_negative_and_positive_odd_numbers_both_count() {
        assert_eq!(sum_of_odd_squares(&[3, -3]), 18);
    }

    #[test_guard::test]
    fn duplicates_are_all_counted() {
        assert_eq!(sum_of_odd_squares(&[5, 5, 5]), 75);
    }

    #[test_guard::test]
    fn squares_beyond_the_i32_range_are_exact() {
        assert_eq!(sum_of_odd_squares(&[65_537]), 4_295_098_369);
    }

    #[test_guard::test]
    fn the_largest_square_that_fits_in_i64() {
        assert_eq!(
            sum_of_odd_squares(&[3_037_000_499, 2]),
            9_223_372_030_926_249_001
        );
    }

    #[test_guard::test]
    fn first_and_last_elements_are_included() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 2, 3]), 10);
    }
}
