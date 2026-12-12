/// Exercise 9. Adds up the squares of the odd numbers of `numbers`.
///
/// Review of exercise 2: one iterator chain, ending in `sum` instead of `collect`.
/// Beware: `-3 % 2` is `-1` in Rust, not `1`, so test for `n % 2 != 0`.
pub fn sum_of_odd_squares(numbers: &[i64]) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_squares_are_added() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn negative_odd_numbers_count() {
        assert_eq!(sum_of_odd_squares(&[-3, -2]), 9);
    }

    #[test]
    fn no_odd_numbers_sum_to_zero() {
        assert_eq!(sum_of_odd_squares(&[2, 4]), 0);
    }
}
