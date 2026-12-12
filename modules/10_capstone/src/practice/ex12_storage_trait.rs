use std::collections::HashMap;

/// Something that stores text values under text keys.
pub trait Storage {
    fn set(&mut self, key: &str, value: &str);
    fn get(&self, key: &str) -> Option<String>;

    /// Exercise 12a. Default method: returns the value under `key`, or `default` when there is none.
    fn get_or(&self, key: &str, default: &str) -> String {
        todo!()
    }
}

/// Storage in a `HashMap`.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    data: HashMap<String, String>,
}

/// Exercise 12b.
impl Storage for MemoryStorage {
    fn set(&mut self, key: &str, value: &str) {
        todo!()
    }

    fn get(&self, key: &str) -> Option<String> {
        todo!()
    }
}

/// Wraps any storage and records every `set` as `"set <key>"`, in order.
///
/// Review of module 6: a generic struct over a trait. `LoggingStorage<MemoryStorage>` is a concrete type
/// checked at compile time, with no `Box` and no dynamic dispatch.
#[derive(Debug, Default)]
pub struct LoggingStorage<S: Storage> {
    inner: S,
    pub log: Vec<String>,
}

impl<S: Storage> LoggingStorage<S> {
    /// Wraps `inner`, with an empty log.
    pub fn new(inner: S) -> Self {
        LoggingStorage {
            inner,
            log: Vec::new(),
        }
    }
}

/// Exercise 12c. Forwards both methods to `inner`; `set` also appends to the log. `get` is not logged.
impl<S: Storage> Storage for LoggingStorage<S> {
    fn set(&mut self, key: &str, value: &str) {
        todo!()
    }

    fn get(&self, key: &str) -> Option<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_storage_keeps_values() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "1");
        storage.set("a", "2");
        assert_eq!((storage.get("a"), storage.get("b")), (Some("2".to_string()), None));
    }

    #[test]
    fn get_or_falls_back_to_the_default() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "1");
        assert_eq!((storage.get_or("a", "?"), storage.get_or("b", "?")), ("1".to_string(), "?".to_string()));
    }

    #[test]
    fn logging_storage_records_sets() {
        let mut storage = LoggingStorage::new(MemoryStorage::default());
        storage.set("a", "1");
        storage.get("a");
        storage.set("b", "2");
        assert_eq!(storage.log, vec!["set a", "set b"]);
        assert_eq!(storage.get_or("b", "?"), "2");
    }
}
