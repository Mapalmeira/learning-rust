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
    ///
    /// `HashMap::insert` returns the previous value, which is exactly what the history needs.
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
    /// When the key had no value before, undoing removes it. Review of modules 3 and 5: `Vec::pop`
    /// and a `match` on the `Option` that was recorded.
    pub fn undo(&mut self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_restores_the_previous_value() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("a", "2");
        assert!(store.undo());
        assert_eq!(store.get("a"), Some("1"));
    }

    #[test]
    fn undo_removes_a_new_key() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.undo();
        assert_eq!(store.get("a"), None);
    }

    #[test]
    fn undo_goes_back_step_by_step() {
        let mut store = UndoStore::default();
        store.set("a", "1");
        store.set("b", "2");
        store.set("a", "3");
        store.undo();
        store.undo();
        assert_eq!((store.get("a"), store.get("b")), (Some("1"), None));
    }

    #[test]
    fn nothing_to_undo() {
        assert!(!UndoStore::default().undo());
    }
}
