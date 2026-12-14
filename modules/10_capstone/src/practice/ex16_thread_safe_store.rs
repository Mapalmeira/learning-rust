use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The multi-threaded counterpart of `SharedStore` (exercise 15).
/// Cloning gives another handle that can be moved to another thread.
#[derive(Debug, Clone, Default)]
pub struct ThreadSafeStore {
    data: Arc<Mutex<HashMap<String, i64>>>,
}

impl ThreadSafeStore {
    /// Exercise 16a. Stores `value` under `key`.
    pub fn set(&self, key: &str, value: i64) {
        todo!()
    }

    /// Exercise 16b. Returns the value under `key`.
    pub fn get(&self, key: &str) -> Option<i64> {
        todo!()
    }

    /// Exercise 16c. Adds `amount` to the value under `key` (a missing key counts as 0) and returns the new value.
    ///
    /// Increments made by several threads at once must never be lost.
    pub fn increment(&self, key: &str, amount: i64) -> i64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    use std::sync::mpsc;
    use std::time::Duration;

    /// Runs `body` on its own thread and fails the test when it does not finish,
    /// so that a deadlocking solution fails instead of hanging. A correct solution
    /// finishes in milliseconds, far inside the limit.
    fn finishes<T: Send + 'static>(body: impl FnOnce() -> T + Send + 'static) -> T {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(body());
        });
        receiver
            .recv_timeout(Duration::from_secs(20))
            .expect("the operations did not finish (deadlock?) or panicked")
    }

    #[test]
    fn set_and_get() {
        finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", 5);
            assert_eq!((store.get("a"), store.get("b")), (Some(5), None));
        });
    }

    #[test]
    fn increment_starts_from_zero() {
        finishes(|| {
            let store = ThreadSafeStore::default();
            assert_eq!((store.increment("hits", 2), store.increment("hits", 3)), (2, 5));
        });
    }

    #[test]
    fn concurrent_increments_are_not_lost() {
        let total = finishes(|| {
            let store = ThreadSafeStore::default();
            let handles: Vec<_> = (0..8)
                .map(|_| {
                    let store = store.clone();
                    thread::spawn(move || {
                        for _ in 0..1000 {
                            store.increment("hits", 1);
                        }
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
            store.get("hits")
        });
        assert_eq!(total, Some(8000));
    }

    #[test]
    fn set_replaces_the_previous_value() {
        let value = finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", 5);
            store.set("a", -7);
            store.get("a")
        });
        assert_eq!(value, Some(-7));
    }

    #[test]
    fn zero_is_a_stored_value() {
        let value = finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", 0);
            store.get("a")
        });
        assert_eq!(value, Some(0));
    }

    #[test]
    fn increment_returns_the_new_value() {
        let (returned, stored) = finishes(|| {
            let store = ThreadSafeStore::default();
            (store.increment("a", 4), store.get("a"))
        });
        assert_eq!((returned, stored), (4, Some(4)));
    }

    #[test]
    fn increment_by_zero_creates_the_key() {
        let (returned, stored) = finishes(|| {
            let store = ThreadSafeStore::default();
            (store.increment("a", 0), store.get("a"))
        });
        assert_eq!((returned, stored), (0, Some(0)));
    }

    #[test]
    fn increment_adds_to_a_value_that_was_set() {
        let value = finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", 10);
            store.increment("a", 5)
        });
        assert_eq!(value, 15);
    }

    #[test]
    fn increment_by_a_negative_amount_subtracts() {
        let (first, second, stored) = finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", 10);
            (store.increment("a", -3), store.increment("a", -20), store.get("a"))
        });
        assert_eq!((first, second, stored), (7, -13, Some(-13)));
    }

    #[test]
    fn increment_of_a_missing_key_by_a_negative_amount() {
        let value = finishes(|| ThreadSafeStore::default().increment("a", -2));
        assert_eq!(value, -2);
    }

    #[test]
    fn increment_reaches_the_largest_value_without_overflow() {
        let (top, big) = finishes(|| {
            let store = ThreadSafeStore::default();
            store.set("a", i64::MAX - 1);
            store.set("b", 3_000_000_000);
            (store.increment("a", 1), store.increment("b", 3_000_000_000))
        });
        assert_eq!((top, big), (i64::MAX, 6_000_000_000));
    }

    #[test]
    fn keys_are_independent() {
        let values = finishes(|| {
            let store = ThreadSafeStore::default();
            store.increment("a", 1);
            store.increment("b", 10);
            store.set("c", 100);
            (store.get("a"), store.get("b"), store.get("c"))
        });
        assert_eq!(values, (Some(1), Some(10), Some(100)));
    }

    #[test]
    fn handles_share_the_same_map() {
        let value = finishes(|| {
            let store = ThreadSafeStore::default();
            let other = store.clone();
            other.set("a", 1);
            store.increment("a", 1);
            other.get("a")
        });
        assert_eq!(value, Some(2));
    }

    #[test]
    fn every_concurrent_increment_gets_its_own_new_value() {
        let seen = finishes(|| {
            let store = ThreadSafeStore::default();
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    let store = store.clone();
                    thread::spawn(move || {
                        (0..250).map(|_| store.increment("hits", 1)).collect::<Vec<_>>()
                    })
                })
                .collect();
            let mut seen: Vec<i64> = handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap())
                .collect();
            seen.sort();
            seen
        });
        assert_eq!(seen, (1..=1000).collect::<Vec<i64>>());
    }

    #[test]
    fn concurrent_increments_and_decrements_cancel_out() {
        let balance = finishes(|| {
            let store = ThreadSafeStore::default();
            let handles: Vec<_> = [1, -1, 1, -1]
                .into_iter()
                .map(|amount| {
                    let store = store.clone();
                    thread::spawn(move || {
                        for _ in 0..500 {
                            store.increment("balance", amount);
                        }
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
            store.get("balance")
        });
        assert_eq!(balance, Some(0));
    }

    #[test]
    fn concurrent_sets_of_different_keys_are_all_kept() {
        let values = finishes(|| {
            let store = ThreadSafeStore::default();
            let handles: Vec<_> = (0..8)
                .map(|n| {
                    let store = store.clone();
                    thread::spawn(move || store.set(&format!("key{n}"), n))
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
            (0..8).map(|n| store.get(&format!("key{n}"))).collect::<Vec<_>>()
        });
        assert_eq!(values, (0..8).map(Some).collect::<Vec<_>>());
    }
}
