use std::collections::BTreeSet;

/// Exercise 8. Returns the distinct numbers of `numbers` in ascending order.
pub fn unique_sorted(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn duplicates_are_removed_and_sorted() {
        assert_eq!(unique_sorted(&[3, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    #[test_guard::test]
    fn unique_of_empty_slice() {
        assert_eq!(unique_sorted(&[]), Vec::<i32>::new());
    }

    #[test_guard::test]
    fn unique_of_a_single_number() {
        assert_eq!(unique_sorted(&[5]), vec![5]);
    }

    #[test_guard::test]
    fn unique_of_equal_numbers_keeps_one() {
        assert_eq!(unique_sorted(&[4, 4, 4, 4]), vec![4]);
    }

    #[test_guard::test]
    fn unique_of_descending_numbers_is_ascending() {
        assert_eq!(unique_sorted(&[5, 4, 3, 2, 1]), vec![1, 2, 3, 4, 5]);
    }

    #[test_guard::test]
    fn unique_of_sorted_numbers_is_unchanged() {
        assert_eq!(unique_sorted(&[1, 2, 3]), vec![1, 2, 3]);
    }

    #[test_guard::test]
    fn unique_orders_negative_numbers_before_positive_ones() {
        assert_eq!(unique_sorted(&[2, -1, 0, -5, -1]), vec![-5, -1, 0, 2]);
    }

    #[test_guard::test]
    fn unique_keeps_the_extreme_values() {
        assert_eq!(
            unique_sorted(&[i32::MAX, 0, i32::MIN, i32::MAX, i32::MIN]),
            vec![i32::MIN, 0, i32::MAX]
        );
    }

    #[test_guard::test]
    fn unique_keeps_neighbouring_numbers() {
        assert_eq!(unique_sorted(&[2, 1, 2, 1, 3]), vec![1, 2, 3]);
    }

    #[test_guard::test]
    fn unique_does_not_change_the_input() {
        let numbers = [3, 1, 3];
        unique_sorted(&numbers);
        assert_eq!(numbers, [3, 1, 3]);
    }
}
