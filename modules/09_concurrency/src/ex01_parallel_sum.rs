use std::thread;

/// Exercise 1. Adds up `numbers` using `workers` threads.
///
/// Split the numbers into at most `workers` chunks, sum each chunk in its own thread,
/// then add the partial sums. A spawned thread may outlive the function, so it must own its data:
/// copy each chunk with `to_vec` and give it to the thread with `move`.
/// `thread::spawn` returns a handle; `handle.join().unwrap()` waits for the result.
///
/// # Panics
/// Panics when `workers` is 0.
pub fn parallel_sum(numbers: Vec<u64>, workers: usize) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_sum_of_a_range() {
        assert_eq!(parallel_sum((1..=1000).collect(), 4), 500_500);
    }

    #[test]
    fn parallel_sum_with_one_worker() {
        assert_eq!(parallel_sum(vec![1, 2, 3], 1), 6);
    }

    #[test]
    fn parallel_sum_with_more_workers_than_numbers() {
        assert_eq!(parallel_sum(vec![1, 2, 3], 10), 6);
    }

    #[test]
    fn parallel_sum_of_nothing() {
        assert_eq!(parallel_sum(vec![], 3), 0);
    }

    #[test]
    #[should_panic(expected = "at least one worker")]
    fn parallel_sum_rejects_zero_workers() {
        parallel_sum(vec![1], 0);
    }
}
