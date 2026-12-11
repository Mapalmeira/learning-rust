//! Module 9: threads, channels and shared state.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p concurrency`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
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

/// Exercise 2. Starts `threads` threads that each add 1 to one shared counter `increments` times.
/// Returns the final value, which must be `threads * increments`.
///
/// Share the counter with `Arc<Mutex<usize>>`: `Arc` lets several threads own it,
/// and `Mutex` lets only one of them change it at a time. Call `lock().unwrap()` to get access.
pub fn count_with_mutex(threads: usize, increments: usize) -> usize {
    todo!()
}

/// Exercise 3. Squares every input in a worker thread and returns the results in the same order.
///
/// The main thread sends the inputs through one channel; the worker receives them,
/// and sends each square back through a second channel. A receiver stops waiting once
/// every sender is dropped, so drop the main thread's sender after sending the last input.
pub fn square_pipeline(inputs: Vec<i32>) -> Vec<i32> {
    todo!()
}

/// Exercise 4. Counts the words of several texts at once, ignoring case.
///
/// Start one thread per text. Each thread counts its own text and sends its `HashMap` through a channel.
/// The main thread merges all received maps into one total.
pub fn parallel_word_count(texts: Vec<String>) -> HashMap<String, usize> {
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

    #[test]
    fn mutex_counter_loses_no_increment() {
        assert_eq!(count_with_mutex(8, 1000), 8000);
    }

    #[test]
    fn mutex_counter_without_threads() {
        assert_eq!(count_with_mutex(0, 1000), 0);
    }

    #[test]
    fn pipeline_squares_in_order() {
        assert_eq!(square_pipeline(vec![1, -2, 3]), vec![1, 4, 9]);
    }

    #[test]
    fn pipeline_of_no_input() {
        assert_eq!(square_pipeline(vec![]), Vec::<i32>::new());
    }

    #[test]
    fn word_count_merges_all_texts() {
        let texts = vec!["a b a".to_string(), "B c".to_string(), "a".to_string()];
        let counts = parallel_word_count(texts);
        let mut entries: Vec<_> = counts.into_iter().collect();
        entries.sort();
        assert_eq!(
            entries,
            vec![
                ("a".to_string(), 3),
                ("b".to_string(), 2),
                ("c".to_string(), 1)
            ]
        );
    }

    #[test]
    fn word_count_of_no_text() {
        assert!(parallel_word_count(vec![]).is_empty());
    }
}
