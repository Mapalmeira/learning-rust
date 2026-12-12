use std::cell::RefCell;

/// A value that records its own destruction in a log.
pub struct Guard<'a> {
    log: &'a RefCell<Vec<String>>,
    name: &'static str,
}

impl<'a> Guard<'a> {
    /// Creates a guard that reports to `log` when it is dropped.
    pub fn new(log: &'a RefCell<Vec<String>>, name: &'static str) -> Self {
        Guard { log, name }
    }
}

/// Exercise 3. Pushes `"dropped <name>"` onto the log when the guard goes out of scope.
///
/// Rust calls `drop` automatically, in the reverse order of creation.
/// This is the same idea as C++ destructors or Python's `with` blocks, without any explicit call.
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        // Record the drop in the log here. A `todo!()` would panic inside `drop`, so this body stays empty.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_are_dropped_in_reverse_order() {
        let log = RefCell::new(Vec::new());
        {
            let _first = Guard::new(&log, "first");
            let _second = Guard::new(&log, "second");
        }
        assert_eq!(*log.borrow(), ["dropped second", "dropped first"]);
    }

    #[test]
    fn explicit_drop_runs_immediately() {
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "early");
        drop(guard);
        assert_eq!(*log.borrow(), ["dropped early"]);
    }

    #[test]
    fn moved_guard_is_dropped_only_once() {
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "moved");
        let new_owner = guard;
        drop(new_owner);
        assert_eq!(log.borrow().len(), 1);
    }
}
