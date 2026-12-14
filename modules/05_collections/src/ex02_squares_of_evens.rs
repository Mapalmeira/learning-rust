/// Exercise 2. Returns the squares of the even numbers in `numbers`, in their original order.
///
/// Solve it with an iterator chain, without a `for` loop.
pub fn squares_of_evens(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn squares_keep_only_even_numbers() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
    }

    #[test_guard::test]
    fn squares_of_odd_numbers_only() {
        assert_eq!(squares_of_evens(&[1, 3]), Vec::<i32>::new());
    }

    #[test_guard::test]
    fn squares_of_empty_slice() {
        assert_eq!(squares_of_evens(&[]), Vec::<i32>::new());
    }

    #[test_guard::test]
    fn squares_keep_the_original_order() {
        assert_eq!(squares_of_evens(&[6, 2, 4]), vec![36, 4, 16]);
    }

    #[test_guard::test]
    fn squares_keep_duplicates() {
        assert_eq!(squares_of_evens(&[2, 2, 3, 2]), vec![4, 4, 4]);
    }

    #[test_guard::test]
    fn zero_is_even() {
        assert_eq!(squares_of_evens(&[0, 1]), vec![0]);
    }

    #[test_guard::test]
    fn negative_even_numbers_are_squared_and_negative_odd_numbers_dropped() {
        assert_eq!(squares_of_evens(&[-2, -3, -4]), vec![4, 16]);
    }

    #[test_guard::test]
    fn square_of_a_large_even_number() {
        assert_eq!(squares_of_evens(&[46_340]), vec![2_147_395_600]);
    }

    #[test_guard::test]
    fn single_even_and_single_odd_element() {
        assert_eq!(
            (squares_of_evens(&[8]), squares_of_evens(&[7])),
            (vec![64], Vec::<i32>::new())
        );
    }
}
