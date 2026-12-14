/// Exercise 11. Adds up the numbers in `numbers`. An empty slice sums to 0.
/// The sum fits in an `i32`.
pub fn sum_slice(numbers: &[i32]) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn sum_of_an_array() {
        assert_eq!(sum_slice(&[1, 2, 3]), 6);
    }

    #[test_guard::test]
    fn sum_of_part_of_a_vector() {
        let numbers = vec![10, 20, 30, 40];
        assert_eq!(sum_slice(&numbers[1..3]), 50);
    }

    #[test_guard::test]
    fn sum_of_empty_slice() {
        assert_eq!(sum_slice(&[]), 0);
    }

    #[test_guard::test]
    fn caller_keeps_its_vector() {
        let numbers = vec![1, 1];
        let total = sum_slice(&numbers);
        assert_eq!((total, numbers.len()), (2, 2));
    }

    #[test_guard::test]
    fn sum_of_one_number() {
        assert_eq!(sum_slice(&[-7]), -7);
    }

    #[test_guard::test]
    fn sum_includes_the_first_element() {
        assert_eq!(sum_slice(&[100, 0, 0]), 100);
    }

    #[test_guard::test]
    fn sum_includes_the_last_element() {
        assert_eq!(sum_slice(&[0, 0, 100]), 100);
    }

    #[test_guard::test]
    fn sum_of_negative_numbers() {
        assert_eq!(sum_slice(&[-1, -2, -3]), -6);
    }

    #[test_guard::test]
    fn sum_of_opposite_numbers_is_zero() {
        assert_eq!(sum_slice(&[5, -5, 7, -7]), 0);
    }

    #[test_guard::test]
    fn sum_of_mixed_numbers() {
        assert_eq!(sum_slice(&[10, -3, 4, -20]), -9);
    }

    #[test_guard::test]
    fn sum_reaches_the_largest_value() {
        assert_eq!(sum_slice(&[i32::MAX - 1, 1]), i32::MAX);
    }

    #[test_guard::test]
    fn sum_reaches_the_smallest_value() {
        assert_eq!(sum_slice(&[i32::MIN + 1, -1]), i32::MIN);
    }

    #[test_guard::test]
    fn sum_of_the_two_extremes() {
        assert_eq!(sum_slice(&[i32::MIN, i32::MAX]), -1);
    }

    #[test_guard::test]
    fn sum_of_a_prefix_and_of_a_suffix() {
        let numbers = vec![1, 2, 4, 8];
        assert_eq!(sum_slice(&numbers[..1]), 1);
        assert_eq!(sum_slice(&numbers[3..]), 8);
        assert_eq!(sum_slice(&numbers[4..]), 0);
    }
}
