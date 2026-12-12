use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 2. Starts `threads` threads that each add 1 to one shared counter `increments` times.
/// Returns the final value, which must be `threads * increments`.
///
/// Share the counter with `Arc<Mutex<usize>>`: `Arc` lets several threads own it,
/// and `Mutex` lets only one of them change it at a time. Call `lock().unwrap()` to get access.
pub fn count_with_mutex(threads: usize, increments: usize) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutex_counter_loses_no_increment() {
        assert_eq!(count_with_mutex(8, 1000), 8000);
    }

    #[test]
    fn mutex_counter_without_threads() {
        assert_eq!(count_with_mutex(0, 1000), 0);
    }
}
