use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 2. Starts `threads` threads that each add 1 to one shared counter `increments` times.
/// Returns the final value, which must be `threads * increments`.
///
/// Share the counter with `Arc<Mutex<usize>>`.
pub fn count_with_mutex(threads: usize, increments: usize) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn mutex_counter_loses_no_increment() {
        assert_eq!(count_with_mutex(8, 1000), 8000);
    }

    #[test_guard::test]
    fn mutex_counter_without_threads() {
        assert_eq!(count_with_mutex(0, 1000), 0);
    }

    #[test_guard::test]
    fn mutex_counter_of_one_thread_and_one_increment() {
        assert_eq!(count_with_mutex(1, 1), 1);
    }

    #[test_guard::test]
    fn mutex_counter_without_increments() {
        assert_eq!(count_with_mutex(5, 0), 0);
    }

    #[test_guard::test]
    fn mutex_counter_multiplies_threads_by_increments() {
        assert_eq!(count_with_mutex(3, 5), 15);
        assert_eq!(count_with_mutex(5, 3), 15);
        assert_eq!(count_with_mutex(1, 1000), 1000);
    }

    #[test_guard::test]
    fn mutex_counter_with_many_threads() {
        assert_eq!(count_with_mutex(100, 100), 10_000);
    }
}
