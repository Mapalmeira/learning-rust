use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A handle to a key-value map shared by several parts of a single-threaded program.
///
/// Cloning the handle (`#[derive(Clone)]` clones the `Rc`) gives another handle to the same map.
#[derive(Debug, Clone, Default)]
pub struct SharedStore {
    data: Rc<RefCell<HashMap<String, String>>>,
}

impl SharedStore {
    /// Exercise 15a. Stores `value` under `key`; every handle sees it.
    ///
    /// Review of module 8: `&self` is enough, because `RefCell` checks the borrow at run time.
    pub fn set(&self, key: &str, value: &str) {
        todo!()
    }

    /// Exercise 15b. Returns a copy of the value under `key`.
    ///
    /// A reference into the map cannot be returned: it would outlive the `Ref` guard from `borrow()`.
    pub fn get(&self, key: &str) -> Option<String> {
        todo!()
    }

    /// Exercise 15c. Applies `f` to the value under `key` and stores the result.
    /// Returns `false` and changes nothing when the key is missing.
    ///
    /// Review of module 5: a closure parameter. Hold the mutable borrow only while you need it.
    pub fn update(&self, key: &str, f: impl Fn(&str) -> String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_share_the_data() {
        let store = SharedStore::default();
        let other = store.clone();
        other.set("a", "1");
        assert_eq!(store.get("a"), Some("1".to_string()));
    }

    #[test]
    fn update_changes_an_existing_value() {
        let store = SharedStore::default();
        store.set("name", "ada");
        assert!(store.update("name", |v| v.to_uppercase()));
        assert_eq!(store.get("name"), Some("ADA".to_string()));
    }

    #[test]
    fn update_of_a_missing_key() {
        let store = SharedStore::default();
        assert!(!store.update("x", |v| v.to_string()));
        assert_eq!(store.get("x"), None);
    }
}
