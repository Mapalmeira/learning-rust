use std::thread;

/// Exercise 12. Counts the primes below `limit` using `workers` scoped threads.
///
/// Give each worker every `workers`-th number: worker `w` checks `w, w + workers, w + 2 * workers, ...`.
///
/// # Panics
/// Panics when `workers` is 0, with a message that contains `at least one worker`.
pub fn count_primes(limit: u32, workers: usize) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn primes_below_one_hundred() {
        assert_eq!(count_primes(100, 4), 25);
    }

    #[test_guard::test]
    fn result_does_not_depend_on_the_workers() {
        assert_eq!(
            (count_primes(10_000, 1), count_primes(10_000, 7)),
            (1229, 1229)
        );
    }

    #[test_guard::test]
    fn no_primes_below_two() {
        assert_eq!(count_primes(2, 3), 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "at least one worker")]
    fn zero_workers_panics() {
        count_primes(10, 0);
    }

    fn naive_count(limit: u32) -> usize {
        (2..limit).filter(|n| (2..*n).all(|d| n % d != 0)).count()
    }

    #[test_guard::test]
    fn small_limits() {
        let table = [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 1),
            (4, 2),
            (5, 2),
            (6, 3),
            (7, 3),
            (8, 4),
        ];
        for (limit, expected) in table {
            assert_eq!(count_primes(limit, 2), expected, "limit {limit}");
        }
    }

    #[test_guard::test]
    fn the_limit_itself_is_not_counted() {
        assert_eq!(count_primes(97, 3), 24);
        assert_eq!(count_primes(98, 3), 25);
    }

    #[test_guard::test]
    fn squares_of_primes_are_not_primes() {
        assert_eq!(count_primes(26, 1), 9);
        assert_eq!(count_primes(50, 1), 15);
    }

    #[test_guard::test]
    fn matches_a_naive_count_for_every_worker_count() {
        for limit in 0..120 {
            for workers in [1, 2, 3, 5, 16] {
                assert_eq!(
                    count_primes(limit, workers),
                    naive_count(limit),
                    "limit {limit}, {workers} workers"
                );
            }
        }
    }

    #[test_guard::test]
    fn more_workers_than_numbers() {
        assert_eq!(count_primes(10, 100), 4);
        assert_eq!(count_primes(0, 5), 0);
    }

    #[test_guard::test]
    fn as_many_workers_as_numbers() {
        assert_eq!(count_primes(10, 10), 4);
    }

    #[test_guard::test]
    fn primes_below_one_thousand() {
        assert_eq!(count_primes(1000, 4), 168);
    }
}
