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
/// Review of exercises 2 and 3: `Rc<RefCell<...>>` shared between owners, and `Drop` run automatically.
/// Remove only one occurrence: the same name may be open twice. `Vec::iter().position` finds it.
impl Drop for Handle {
    fn drop(&mut self) {
        // Remove the name here. A `todo!()` would panic inside `drop`, so this body stays empty.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_handles_are_listed() {
        let registry = Registry::new();
        let _a = registry.open("a.txt");
        let _b = registry.open("b.txt");
        assert_eq!(registry.open_names(), vec!["a.txt", "b.txt"]);
    }

    #[test]
    fn dropping_a_handle_closes_it() {
        let registry = Registry::new();
        let a = registry.open("a.txt");
        let _b = registry.open("b.txt");
        drop(a);
        assert_eq!(registry.open_names(), vec!["b.txt"]);
    }

    #[test]
    fn same_name_opened_twice_closes_once() {
        let registry = Registry::new();
        let first = registry.open("log");
        let _second = registry.open("log");
        drop(first);
        assert_eq!(registry.open_names(), vec!["log"]);
    }

    #[test]
    fn handles_going_out_of_scope_close() {
        let registry = Registry::new();
        {
            let handle = registry.open("tmp");
            assert_eq!(handle.name(), "tmp");
        }
        assert!(registry.open_names().is_empty());
    }
}
