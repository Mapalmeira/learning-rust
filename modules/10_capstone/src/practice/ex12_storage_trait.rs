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

    #[test_guard::test]
    fn memory_storage_keeps_values() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "1");
        storage.set("a", "2");
        assert_eq!(
            (storage.get("a"), storage.get("b")),
            (Some("2".to_string()), None)
        );
    }

    #[test_guard::test]
    fn get_or_falls_back_to_the_default() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "1");
        assert_eq!(
            (storage.get_or("a", "?"), storage.get_or("b", "?")),
            ("1".to_string(), "?".to_string())
        );
    }

    #[test_guard::test]
    fn logging_storage_records_sets() {
        let mut storage = LoggingStorage::new(MemoryStorage::default());
        storage.set("a", "1");
        storage.get("a");
        storage.set("b", "2");
        assert_eq!(storage.log, vec!["set a", "set b"]);
        assert_eq!(storage.get_or("b", "?"), "2");
    }

    /// A storage that knows nothing about `get_or`, to check the default method alone.
    struct Fixed(Option<&'static str>);

    impl Storage for Fixed {
        fn set(&mut self, _key: &str, _value: &str) {}

        fn get(&self, _key: &str) -> Option<String> {
            self.0.map(str::to_string)
        }
    }

    #[test_guard::test]
    fn default_get_or_works_for_any_storage() {
        assert_eq!(Fixed(Some("v")).get_or("k", "d"), "v");
        assert_eq!(Fixed(None).get_or("k", "d"), "d");
    }

    #[test_guard::test]
    fn get_or_returns_an_empty_stored_value_instead_of_the_default() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "");
        assert_eq!(storage.get_or("a", "?"), "");
    }

    #[test_guard::test]
    fn get_or_may_have_an_empty_default() {
        assert_eq!(MemoryStorage::default().get_or("a", ""), "");
    }

    #[test_guard::test]
    fn memory_storage_starts_empty() {
        assert_eq!(MemoryStorage::default().get("a"), None);
    }

    #[test_guard::test]
    fn memory_storage_keys_are_independent() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "1");
        storage.set("b", "2");
        assert_eq!(
            (storage.get("a"), storage.get("b"), storage.get("A")),
            (Some("1".to_string()), Some("2".to_string()), None)
        );
    }

    #[test_guard::test]
    fn memory_storage_keeps_empty_values_and_unicode() {
        let mut storage = MemoryStorage::default();
        storage.set("a", "");
        storage.set("clé", "日本");
        assert_eq!(
            (storage.get("a"), storage.get("clé")),
            (Some(String::new()), Some("日本".to_string()))
        );
    }

    #[test_guard::test]
    fn logging_storage_logs_every_set_even_for_the_same_key() {
        let mut storage = LoggingStorage::new(MemoryStorage::default());
        storage.set("a", "1");
        storage.set("a", "2");
        assert_eq!(storage.log, vec!["set a", "set a"]);
    }

    #[test_guard::test]
    fn logging_storage_logs_the_key_and_not_the_value() {
        let mut storage = LoggingStorage::new(MemoryStorage::default());
        storage.set("my key", "secret value");
        assert_eq!(storage.log, vec!["set my key"]);
    }

    #[test_guard::test]
    fn logging_storage_forwards_set_to_the_inner_storage() {
        let mut storage = LoggingStorage::new(MemoryStorage::default());
        storage.set("a", "1");
        assert_eq!(storage.inner.get("a"), Some("1".to_string()));
    }

    #[test_guard::test]
    fn logging_storage_get_reads_from_the_inner_storage_and_logs_nothing() {
        let mut inner = MemoryStorage::default();
        inner.set("a", "1");
        let storage = LoggingStorage::new(inner);
        assert_eq!(
            (storage.get("a"), storage.get("b")),
            (Some("1".to_string()), None)
        );
        assert_eq!(storage.get_or("b", "?"), "?");
        assert!(storage.log.is_empty());
    }

    #[test_guard::test]
    fn logging_storages_can_be_nested() {
        let mut storage = LoggingStorage::new(LoggingStorage::new(MemoryStorage::default()));
        storage.set("a", "1");
        assert_eq!(storage.log, vec!["set a"]);
        assert_eq!(storage.inner.log, vec!["set a"]);
        assert_eq!(storage.get("a"), Some("1".to_string()));
    }
}
