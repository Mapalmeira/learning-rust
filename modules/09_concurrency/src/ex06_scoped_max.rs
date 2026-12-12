use std::thread;

/// Exercise 6. Finds the largest number of `numbers` using `workers` scoped threads,
/// or returns `None` when `numbers` is empty.
///
/// Split the slice into at most `workers` chunks with `chunks`, find each chunk's maximum in its own thread,
/// then take the maximum of the partial results. `thread::scope` lets the threads borrow the chunks
/// directly: no `to_vec` and no `Arc` are needed. Review of module 3: the result is an `Option`.
///
/// # Panics
/// Panics when `workers` is 0, with a message that contains `at least one worker`.
pub fn scoped_max(numbers: &[i32], workers: usize) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_of_a_large_slice() {
        let numbers: Vec<i32> = (0..10_000).map(|i| (i * 7919) % 10_007).collect();
        assert_eq!(scoped_max(&numbers, 4), numbers.iter().copied().max());
    }

    #[test]
    fn more_workers_than_numbers() {
        assert_eq!(scoped_max(&[3, -1, 2], 8), Some(3));
    }

    #[test]
    fn max_of_nothing() {
        assert_eq!(scoped_max(&[], 2), None);
    }

    #[test]
    #[should_panic(expected = "at least one worker")]
    fn zero_workers_panics() {
        scoped_max(&[1], 0);
    }
}
