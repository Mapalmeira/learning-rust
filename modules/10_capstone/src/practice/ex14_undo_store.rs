use std::collections::HashMap;

/// A key-value store whose changes can be undone, most recent first.
#[derive(Debug, Default)]
pub struct UndoStore {
    data: HashMap<String, String>,
    /// For every `set`, the key and the value it had before (`None` when it was missing).
    history: Vec<(String, Option<String>)>,
}

impl UndoStore {
    /// Exercise 14a. Stores `value` under `key` and records what it replaced.
    pub fn set(&mut self, key: &str, value: &str) {
        todo!()
    }

    /// Exercise 14b. Returns the value under `key`, borrowed from the store.
    pub fn get(&self, key: &str) -> Option<&str> {
        todo!()
    }

    /// Exercise 14c. Reverts the most recent `set` that has not been undone yet, and returns `true`,
    /// or returns `false` when there is nothing to undo.
    ///
    /// When the key had no value before, undoing removes it.
    pub fn undo(&mut self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn undo_restores_the_previous_value() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        assert!(store.undo());
        assert_eq!(store.get("a"), Some("1"));
    }

    #[test_guard::test]
    fn undo_removes_a_new_key() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn undo_goes_back_step_by_step() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("b", "2");
        store.set("a", "3");
        store.undo();
        store.undo();
        assert_eq!((store.get("a"), store.get("b")), (Some("1"), None));
    }

    #[test_guard::test]
    fn nothing_to_undo() {
        assert!(!UndoStore::default().undo());
    }

    #[test_guard::test]
    fn a_new_store_has_no_values() {
        assert_eq!(UndoStore::default().get("a"), None);
    }

    #[test_guard::test]
    fn set_replaces_the_value() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        assert_eq!(store.get("a"), Some("2"));
    }

    #[test_guard::test]
    fn keys_are_independent() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("b", "2");
        assert_eq!(
            (store.get("a"), store.get("b"), store.get("c")),
            (Some("1"), Some("2"), None)
        );
    }

    #[test_guard::test]
    fn undo_answers_true_once_per_set() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        store.set("b", "3");
        assert_eq!(
            (store.undo(), store.undo(), store.undo(), store.undo()),
            (true, true, true, false)
        );
    }

    #[test_guard::test]
    fn undoing_every_set_of_a_key_removes_it() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        store.undo();
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn nothing_to_undo_stays_false_and_changes_nothing() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.undo();
        assert_eq!((store.undo(), store.undo()), (false, false));
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn undo_leaves_the_other_keys_alone() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("b", "2");
        store.undo();
        assert_eq!((store.get("a"), store.get("b")), (Some("1"), None));
    }

    #[test_guard::test]
    fn undo_restores_an_empty_previous_value() {
        let mut store = UndoStore::default();
        store.set("a", "");
        store.set("a", "x");
        store.undo();
        assert_eq!(store.get("a"), Some(""));
    }

    #[test_guard::test]
    fn setting_the_same_value_again_is_a_step_of_its_own() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "1");
        store.undo();
        assert_eq!(store.get("a"), Some("1"));
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn a_set_after_an_undo_is_the_next_step_to_undo() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        store.undo();
        store.set("a", "3");
        store.undo();
        assert_eq!(store.get("a"), Some("1"));
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn undo_does_not_redo_an_undone_step() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        store.undo();
        store.undo();
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test_guard::test]
    fn unicode_values_are_restored() {
        let mut store = UndoStore::default();
        store.set("clé", "日本");
        store.set("clé", "é");
        store.undo();
        assert_eq!(store.get("clé"), Some("日本"));
    }
}
