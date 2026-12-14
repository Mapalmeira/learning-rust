use std::thread;

/// Exercise 1. Adds up `numbers` using `workers` threads.
///
/// Split the numbers into at most `workers` chunks, sum each chunk in its own thread,
/// then add the partial sums.
///
/// # Panics
/// Panics when `workers` is 0, even when `numbers` is empty, with a message that contains `at least one worker`.
pub fn parallel_sum(numbers: Vec<u64>, workers: usize) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn parallel_sum_of_a_range() {
        assert_eq!(parallel_sum((1..=1000).collect(), 4), 500_500);
    }

    #[test_guard::test]
    fn parallel_sum_with_one_worker() {
        assert_eq!(parallel_sum(vec![1, 2, 3], 1), 6);
    }

    #[test_guard::test]
    fn parallel_sum_with_more_workers_than_numbers() {
        assert_eq!(parallel_sum(vec![1, 2, 3], 10), 6);
    }

    #[test_guard::test]
    fn parallel_sum_of_nothing() {
        assert_eq!(parallel_sum(vec![], 3), 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "at least one worker")]
    fn parallel_sum_rejects_zero_workers() {
        parallel_sum(vec![1], 0);
    }

    #[test_guard::test]
    fn parallel_sum_of_one_number() {
        assert_eq!(parallel_sum(vec![7], 1), 7);
        assert_eq!(parallel_sum(vec![7], 4), 7);
    }

    #[test_guard::test]
    fn parallel_sum_with_as_many_workers_as_numbers() {
        assert_eq!(parallel_sum(vec![5, 6, 7, 8], 4), 26);
    }

    #[test_guard::test]
    fn parallel_sum_counts_the_numbers_left_over_by_an_uneven_split() {
        for workers in 1..=12 {
            assert_eq!(
                parallel_sum((1..=10).collect(), workers),
                55,
                "with {workers} workers"
            );
        }
    }

    #[test_guard::test]
    fn parallel_sum_does_not_overflow_below_u64_max() {
        assert_eq!(parallel_sum(vec![u64::MAX - 3, 1, 1, 1], 2), u64::MAX);
        assert_eq!(parallel_sum(vec![u64::MAX, 0], 2), u64::MAX);
    }

    #[test_guard::test]
    fn parallel_sum_keeps_partial_sums_beyond_u32() {
        let big = u32::MAX as u64;
        assert_eq!(parallel_sum(vec![big, big, big, big], 2), 4 * big);
    }

    #[test_guard::test]
    fn parallel_sum_of_zeros_is_zero() {
        assert_eq!(parallel_sum(vec![0; 9], 3), 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "at least one worker")]
    fn parallel_sum_rejects_zero_workers_even_without_numbers() {
        parallel_sum(vec![], 0);
    }
}
