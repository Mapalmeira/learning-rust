use std::cell::RefCell;
use std::rc::Rc;

/// Keeps track of which resources are open.
pub struct Registry {
    open: Rc<RefCell<Vec<String>>>,
}

/// An open resource. Dropping it closes it, which removes its name from the registry.
pub struct Handle {
    name: String,
    open: Rc<RefCell<Vec<String>>>,
}

impl Registry {
    /// Creates a registry with nothing open.
    pub fn new() -> Self {
        Registry {
            open: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Exercise 9a. Records `name` as open and returns a handle that shares the list of open names.
    pub fn open(&self, name: &str) -> Handle {
        todo!()
    }

    /// Exercise 9b. Returns the names that are open now, in the order they were opened.
    pub fn open_names(&self) -> Vec<String> {
        todo!()
    }
}

impl Handle {
    /// Returns the resource's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Exercise 9c. Removes this handle's name from the shared list when the handle is dropped.
///
/// Only one occurrence is removed: the same name may be open twice.
impl Drop for Handle {
    fn drop(&mut self) {
        // A `todo!()` here would panic inside `drop`, so this body starts empty.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn open_handles_are_listed() {
        let registry = Registry::new();
        let _a = registry.open("a.txt");
        let _b = registry.open("b.txt");
        assert_eq!(registry.open_names(), vec!["a.txt", "b.txt"]);
    }

    #[test_guard::test]
    fn dropping_a_handle_closes_it() {
        let registry = Registry::new();
        let a = registry.open("a.txt");
        let _b = registry.open("b.txt");
        drop(a);
        assert_eq!(registry.open_names(), vec!["b.txt"]);
    }

    #[test_guard::test]
    fn same_name_opened_twice_closes_once() {
        let registry = Registry::new();
        let first = registry.open("log");
        let _second = registry.open("log");
        drop(first);
        assert_eq!(registry.open_names(), vec!["log"]);
    }

    #[test_guard::test]
    fn handles_going_out_of_scope_close() {
        let registry = Registry::new();
        {
            let handle = registry.open("tmp");
            assert_eq!(handle.name(), "tmp");
        }
        assert!(registry.open_names().is_empty());
    }

    #[test_guard::test]
    fn new_registry_has_nothing_open() {
        assert_eq!(Registry::new().open_names(), Vec::<String>::new());
    }

    #[test_guard::test]
    fn open_records_the_name_immediately() {
        let registry = Registry::new();
        let _handle = registry.open("a");
        assert_eq!(registry.open_names(), vec!["a"]);
    }

    #[test_guard::test]
    fn handle_reports_the_name_it_was_opened_with() {
        let registry = Registry::new();
        let handle = registry.open("data.csv");
        assert_eq!(handle.name(), "data.csv");
    }

    #[test_guard::test]
    fn names_are_listed_in_the_order_they_were_opened() {
        let registry = Registry::new();
        let _c = registry.open("c");
        let _a = registry.open("a");
        let _b = registry.open("b");
        assert_eq!(registry.open_names(), vec!["c", "a", "b"]);
    }

    #[test_guard::test]
    fn closing_the_first_handle_keeps_the_order_of_the_rest() {
        let registry = Registry::new();
        let a = registry.open("a");
        let _b = registry.open("b");
        let _c = registry.open("c");
        drop(a);
        assert_eq!(registry.open_names(), vec!["b", "c"]);
    }

    #[test_guard::test]
    fn closing_the_middle_handle_keeps_the_order_of_the_rest() {
        let registry = Registry::new();
        let _a = registry.open("a");
        let b = registry.open("b");
        let _c = registry.open("c");
        drop(b);
        assert_eq!(registry.open_names(), vec!["a", "c"]);
    }

    #[test_guard::test]
    fn closing_the_last_handle_keeps_the_rest() {
        let registry = Registry::new();
        let _a = registry.open("a");
        let _b = registry.open("b");
        let c = registry.open("c");
        drop(c);
        assert_eq!(registry.open_names(), vec!["a", "b"]);
    }

    #[test_guard::test]
    fn closing_every_handle_empties_the_registry() {
        let registry = Registry::new();
        let a = registry.open("a");
        let b = registry.open("b");
        drop(b);
        drop(a);
        assert!(registry.open_names().is_empty());
    }

    #[test_guard::test]
    fn closing_one_of_two_equal_names_removes_exactly_one() {
        let registry = Registry::new();
        let _x = registry.open("x");
        let y = registry.open("log");
        let _z = registry.open("log");
        drop(y);
        assert_eq!(registry.open_names(), vec!["x", "log"]);
    }

    #[test_guard::test]
    fn closing_both_equal_names_removes_both() {
        let registry = Registry::new();
        let first = registry.open("log");
        let second = registry.open("log");
        drop(second);
        drop(first);
        assert!(registry.open_names().is_empty());
    }

    #[test_guard::test]
    fn a_name_can_be_opened_again_after_it_was_closed() {
        let registry = Registry::new();
        drop(registry.open("a"));
        let _again = registry.open("a");
        assert_eq!(registry.open_names(), vec!["a"]);
    }

    #[test_guard::test]
    fn other_names_are_untouched_when_a_handle_closes() {
        let registry = Registry::new();
        let _a = registry.open("a");
        let b = registry.open("b");
        let _a2 = registry.open("a");
        drop(b);
        assert_eq!(registry.open_names(), vec!["a", "a"]);
    }

    #[test_guard::test]
    fn empty_and_non_ascii_names_are_supported() {
        let registry = Registry::new();
        let empty = registry.open("");
        let _accent = registry.open("café ✓");
        assert_eq!(registry.open_names(), vec!["", "café ✓"]);
        drop(empty);
        assert_eq!(registry.open_names(), vec!["café ✓"]);
    }

    #[test_guard::test]
    fn a_moved_handle_closes_once_when_its_new_owner_drops_it() {
        fn consume(_handle: Handle) {}
        let registry = Registry::new();
        let handle = registry.open("moved");
        let _other = registry.open("other");
        consume(handle);
        assert_eq!(registry.open_names(), vec!["other"]);
    }

    #[test_guard::test]
    fn handles_in_a_vec_close_when_the_vec_is_dropped() {
        let registry = Registry::new();
        let handles = vec![registry.open("a"), registry.open("b")];
        assert_eq!(registry.open_names().len(), 2);
        drop(handles);
        assert!(registry.open_names().is_empty());
    }

    #[test_guard::test]
    fn registries_are_independent() {
        let first = Registry::new();
        let second = Registry::new();
        let _a = first.open("a");
        let _b = second.open("b");
        assert_eq!(first.open_names(), vec!["a"]);
        assert_eq!(second.open_names(), vec!["b"]);
    }

    #[test_guard::test]
    fn open_names_returns_a_copy() {
        let registry = Registry::new();
        let _a = registry.open("a");
        let mut names = registry.open_names();
        names.push("fake".to_string());
        assert_eq!(registry.open_names(), vec!["a"]);
    }

    #[test_guard::test]
    fn handle_can_be_dropped_after_the_registry() {
        let registry = Registry::new();
        let handle = registry.open("late");
        drop(registry);
        assert_eq!(handle.name(), "late");
        drop(handle);
    }
}
