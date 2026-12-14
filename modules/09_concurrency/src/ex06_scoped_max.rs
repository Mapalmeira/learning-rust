use std::thread;

/// Exercise 6. Finds the largest number of `numbers` using `workers` scoped threads,
/// or returns `None` when `numbers` is empty.
///
/// Split the slice into at most `workers` chunks, one thread per chunk, and take the maximum of the partial results.
/// The threads borrow the data directly: no copies and no `Arc`.
///
/// # Panics
/// Panics when `workers` is 0, even when `numbers` is empty, with a message that contains `at least one worker`.
pub fn scoped_max(numbers: &[i32], workers: usize) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn max_of_a_large_slice() {
        let numbers: Vec<i32> = (0..10_000).map(|i| (i * 7919) % 10_007).collect();
        assert_eq!(scoped_max(&numbers, 4), numbers.iter().copied().max());
    }

    #[test_guard::test]
    fn more_workers_than_numbers() {
        assert_eq!(scoped_max(&[3, -1, 2], 8), Some(3));
    }

    #[test_guard::test]
    fn max_of_nothing() {
        assert_eq!(scoped_max(&[], 2), None);
    }

    #[test_guard::test]
    #[should_panic(expected = "at least one worker")]
    fn zero_workers_panics() {
        scoped_max(&[1], 0);
    }

    #[test_guard::test]
    fn max_of_one_number() {
        assert_eq!(scoped_max(&[-8], 1), Some(-8));
        assert_eq!(scoped_max(&[-8], 3), Some(-8));
    }

    #[test_guard::test]
    fn max_of_only_negative_numbers_is_negative() {
        assert_eq!(scoped_max(&[-5, -3, -9, -4], 2), Some(-3));
    }

    #[test_guard::test]
    fn max_of_extreme_values() {
        assert_eq!(scoped_max(&[i32::MIN], 1), Some(i32::MIN));
        assert_eq!(scoped_max(&[i32::MIN, i32::MIN], 2), Some(i32::MIN));
        assert_eq!(scoped_max(&[i32::MIN, i32::MAX, 0], 2), Some(i32::MAX));
    }

    #[test_guard::test]
    fn max_at_every_position_for_every_worker_count() {
        for position in 0..7 {
            let mut numbers = vec![1; 7];
            numbers[position] = 100;
            for workers in 1..=9 {
                assert_eq!(
                    scoped_max(&numbers, workers),
                    Some(100),
                    "max at {position} with {workers} workers"
                );
            }
        }
    }

    #[test_guard::test]
    fn max_with_as_many_workers_as_numbers() {
        assert_eq!(scoped_max(&[4, 9, 2, 7], 4), Some(9));
    }

    #[test_guard::test]
    fn max_of_equal_numbers() {
        assert_eq!(scoped_max(&[6, 6, 6, 6, 6], 2), Some(6));
    }

    #[test_guard::test]
    fn max_with_a_length_not_divisible_by_the_workers() {
        let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        for workers in 1..=12 {
            assert_eq!(scoped_max(&numbers, workers), Some(11), "{workers} workers");
        }
    }

    #[test_guard::test]
    fn max_leaves_the_slice_unchanged() {
        let numbers = vec![3, 1, 2];
        scoped_max(&numbers, 2);
        assert_eq!(numbers, vec![3, 1, 2]);
    }

    #[test_guard::test]
    #[should_panic(expected = "at least one worker")]
    fn zero_workers_panics_even_without_numbers() {
        scoped_max(&[], 0);
    }
}
