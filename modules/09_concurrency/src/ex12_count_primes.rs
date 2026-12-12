use std::thread;

/// Exercise 12. Counts the primes below `limit` using `workers` scoped threads.
///
/// Review of module 1, exercise 4: write a private `is_prime` helper in this file.
/// Give each worker every `workers`-th number (worker `w` checks `w, w + workers, w + 2 * workers, ...`):
/// `(w..limit).step_by(workers)` builds that range. Small numbers are cheap and large ones expensive,
/// so this spreads the work more evenly than contiguous chunks.
///
/// # Panics
/// Panics when `workers` is 0, with a message that contains `at least one worker`.
pub fn count_primes(limit: u32, workers: usize) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_below_one_hundred() {
        assert_eq!(count_primes(100, 4), 25);
    }

    #[test]
    fn result_does_not_depend_on_the_workers() {
        assert_eq!((count_primes(10_000, 1), count_primes(10_000, 7)), (1229, 1229));
    }

    #[test]
    fn no_primes_below_two() {
        assert_eq!(count_primes(2, 3), 0);
    }

    #[test]
    #[should_panic(expected = "at least one worker")]
    fn zero_workers_panics() {
        count_primes(10, 0);
    }
}
