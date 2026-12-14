use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A handle to a key-value map shared by several parts of a single-threaded program.
///
/// Cloning the handle gives another handle to the same map.
#[derive(Debug, Clone, Default)]
pub struct SharedStore {
    data: Rc<RefCell<HashMap<String, String>>>,
}

impl SharedStore {
    /// Exercise 15a. Stores `value` under `key`; every handle sees it.
    pub fn set(&self, key: &str, value: &str) {
        todo!()
    }

    /// Exercise 15b. Returns a copy of the value under `key`.
    pub fn get(&self, key: &str) -> Option<String> {
        todo!()
    }

    /// Exercise 15c. Applies `f` to the value under `key` and stores the result.
    /// Returns `false` and changes nothing when the key is missing.
    pub fn update(&self, key: &str, f: impl Fn(&str) -> String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn handles_share_the_data() {
        let store = SharedStore::default();
        let other = store.clone();
        other.set("a", "1");
        assert_eq!(store.get("a"), Some("1".to_string()));
    }

    #[test_guard::test]
    fn update_changes_an_existing_value() {
        let store = SharedStore::default();
        store.set("name", "ada");
        assert!(store.update("name", |v| v.to_uppercase()));
        assert_eq!(store.get("name"), Some("ADA".to_string()));
    }

    #[test_guard::test]
    fn update_of_a_missing_key() {
        let store = SharedStore::default();
        assert!(!store.update("x", |v| v.to_string()));
        assert_eq!(store.get("x"), None);
    }

    #[test_guard::test]
    fn a_new_store_has_no_values() {
        assert_eq!(SharedStore::default().get("a"), None);
    }

    #[test_guard::test]
    fn sets_through_either_handle_are_seen_by_both() {
        let store = SharedStore::default();
        let other = store.clone();
        store.set("a", "1");
        other.set("b", "2");
        assert_eq!(
            (other.get("a"), store.get("b")),
            (Some("1".to_string()), Some("2".to_string()))
        );
    }

    #[test_guard::test]
    fn a_clone_of_a_clone_shares_the_same_map() {
        let store = SharedStore::default();
        let third = store.clone().clone();
        third.set("a", "1");
        assert_eq!(store.get("a"), Some("1".to_string()));
    }

    #[test_guard::test]
    fn the_data_outlives_the_handle_that_created_it() {
        let store = SharedStore::default();
        let other = store.clone();
        store.set("a", "1");
        drop(store);
        assert_eq!(other.get("a"), Some("1".to_string()));
    }

    #[test_guard::test]
    fn set_replaces_the_previous_value() {
        let store = SharedStore::default();
        store.set("a", "1");
        store.set("a", "2");
        assert_eq!(store.get("a"), Some("2".to_string()));
    }

    #[test_guard::test]
    fn get_returns_a_copy_that_later_sets_do_not_change() {
        let store = SharedStore::default();
        store.set("a", "1");
        let copy = store.get("a");
        store.set("a", "2");
        assert_eq!(copy, Some("1".to_string()));
    }

    #[test_guard::test]
    fn update_is_seen_through_every_handle() {
        let store = SharedStore::default();
        let other = store.clone();
        store.set("a", "x");
        assert!(other.update("a", |v| format!("{v}!")));
        assert_eq!(store.get("a"), Some("x!".to_string()));
    }

    #[test_guard::test]
    fn update_receives_the_value_and_not_the_key() {
        let store = SharedStore::default();
        store.set("key", "value");
        store.update("key", |v| v.to_string() + "+");
        assert_eq!(store.get("key"), Some("value+".to_string()));
    }

    #[test_guard::test]
    fn updates_build_on_each_other() {
        let store = SharedStore::default();
        store.set("a", "x");
        store.update("a", |v| format!("{v}!"));
        store.update("a", |v| format!("{v}!"));
        assert_eq!(store.get("a"), Some("x!!".to_string()));
    }

    #[test_guard::test]
    fn update_can_turn_an_empty_value_into_another() {
        let store = SharedStore::default();
        store.set("a", "");
        assert!(store.update("a", |v| format!("[{v}]")));
        assert_eq!(store.get("a"), Some("[]".to_string()));
    }

    #[test_guard::test]
    fn update_of_a_missing_key_does_not_call_f_or_touch_other_keys() {
        let store = SharedStore::default();
        store.set("a", "1");
        assert!(!store.update("b", |_| panic!("f must not be called for a missing key")));
        assert_eq!(
            (store.get("a"), store.get("b")),
            (Some("1".to_string()), None)
        );
    }

    #[test_guard::test]
    fn update_works_with_unicode_values() {
        let store = SharedStore::default();
        store.set("a", "é");
        store.update("a", |v| v.repeat(2));
        assert_eq!(store.get("a"), Some("éé".to_string()));
    }
}
