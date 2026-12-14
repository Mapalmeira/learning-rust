/// Exercise 10. Returns the running totals of `numbers`: element `i` of the result is the sum of the first `i + 1` numbers.
///
/// `[1, 2, 3]` gives `[1, 3, 6]`. Every running total fits in an `i32`.
pub fn running_total(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn running_total_accumulates() {
        assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    }

    #[test_guard::test]
    fn running_total_with_negatives() {
        assert_eq!(running_total(&[5, -5, 2]), vec![5, 0, 2]);
    }

    #[test_guard::test]
    fn running_total_of_nothing() {
        assert_eq!(running_total(&[]), Vec::<i32>::new());
    }

    #[test_guard::test]
    fn running_total_of_a_single_number() {
        assert_eq!(running_total(&[9]), vec![9]);
    }

    #[test_guard::test]
    fn running_total_of_zeros() {
        assert_eq!(running_total(&[0, 0, 0]), vec![0, 0, 0]);
    }

    #[test_guard::test]
    fn running_total_has_as_many_elements_as_the_input() {
        assert_eq!(running_total(&[1; 50]).len(), 50);
    }

    #[test_guard::test]
    fn running_total_starts_with_the_first_number_itself() {
        assert_eq!(running_total(&[7, 1])[0], 7);
    }

    #[test_guard::test]
    fn running_total_of_equal_numbers() {
        assert_eq!(running_total(&[2, 2, 2, 2]), vec![2, 4, 6, 8]);
    }

    #[test_guard::test]
    fn running_total_of_negative_numbers() {
        assert_eq!(running_total(&[-1, -2, -3]), vec![-1, -3, -6]);
    }

    #[test_guard::test]
    fn running_total_reaches_the_maximum_value() {
        assert_eq!(
            running_total(&[i32::MAX - 1, 1]),
            vec![i32::MAX - 1, i32::MAX]
        );
    }

    #[test_guard::test]
    fn running_total_reaches_the_minimum_value() {
        assert_eq!(
            running_total(&[i32::MIN + 1, -1]),
            vec![i32::MIN + 1, i32::MIN]
        );
    }

    #[test_guard::test]
    fn running_total_does_not_carry_state_between_calls() {
        assert_eq!(
            (running_total(&[1, 2]), running_total(&[1, 2])),
            (vec![1, 3], vec![1, 3])
        );
    }
}
