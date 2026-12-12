use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The multi-threaded counterpart of `SharedStore` (exercise 15): `Arc` instead of `Rc`,
/// `Mutex` instead of `RefCell`. Cloning gives another handle that can be moved to another thread.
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
    /// Review of module 9: read and write under one single `lock()`. Locking once to read and again to write
    /// would let another thread change the value in between, and increments would be lost.
    pub fn increment(&self, key: &str, amount: i64) -> i64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn set_and_get() {
        let store = ThreadSafeStore::default();
        store.set("a", 5);
        assert_eq!((store.get("a"), store.get("b")), (Some(5), None));
    }

    #[test]
    fn increment_starts_from_zero() {
        let store = ThreadSafeStore::default();
        assert_eq!((store.increment("hits", 2), store.increment("hits", 3)), (2, 5));
    }

    #[test]
    fn concurrent_increments_are_not_lost() {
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
        assert_eq!(store.get("hits"), Some(8000));
    }
}
