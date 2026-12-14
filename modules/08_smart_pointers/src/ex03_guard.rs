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
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        // A `todo!()` here would panic inside `drop`, so this body starts empty.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn guards_are_dropped_in_reverse_order() {
        let log = RefCell::new(Vec::new());
        {
            let _first = Guard::new(&log, "first");
            let _second = Guard::new(&log, "second");
        }
        assert_eq!(*log.borrow(), ["dropped second", "dropped first"]);
    }

    #[test_guard::test]
    fn explicit_drop_runs_immediately() {
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "early");
        drop(guard);
        assert_eq!(*log.borrow(), ["dropped early"]);
    }

    #[test_guard::test]
    fn moved_guard_is_dropped_only_once() {
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "moved");
        let new_owner = guard;
        drop(new_owner);
        assert_eq!(log.borrow().len(), 1);
    }

    #[test_guard::test]
    fn moved_guard_is_dropped_once_with_its_name() {
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "moved");
        let new_owner = guard;
        drop(new_owner);
        assert_eq!(*log.borrow(), ["dropped moved"]);
    }

    #[test_guard::test]
    fn nothing_is_logged_while_the_guard_is_alive() {
        let log = RefCell::new(Vec::new());
        let _guard = Guard::new(&log, "alive");
        assert!(log.borrow().is_empty());
    }

    #[test_guard::test]
    fn single_guard_logs_its_name_when_the_scope_ends() {
        let log = RefCell::new(Vec::new());
        {
            let _guard = Guard::new(&log, "scoped");
            assert!(log.borrow().is_empty());
        }
        assert_eq!(*log.borrow(), ["dropped scoped"]);
    }

    #[test_guard::test]
    fn early_drop_comes_before_the_rest_of_the_scope() {
        let log = RefCell::new(Vec::new());
        {
            let _outer = Guard::new(&log, "outer");
            let early = Guard::new(&log, "early");
            drop(early);
            log.borrow_mut().push("body".to_string());
        }
        assert_eq!(*log.borrow(), ["dropped early", "body", "dropped outer"]);
    }

    #[test_guard::test]
    fn inner_scope_guard_is_dropped_before_the_outer_one() {
        let log = RefCell::new(Vec::new());
        {
            let _outer = Guard::new(&log, "outer");
            {
                let _inner = Guard::new(&log, "inner");
            }
            log.borrow_mut().push("between".to_string());
        }
        assert_eq!(*log.borrow(), ["dropped inner", "between", "dropped outer"]);
    }

    #[test_guard::test]
    fn three_guards_are_dropped_in_reverse_order() {
        let log = RefCell::new(Vec::new());
        {
            let _a = Guard::new(&log, "a");
            let _b = Guard::new(&log, "b");
            let _c = Guard::new(&log, "c");
        }
        assert_eq!(*log.borrow(), ["dropped c", "dropped b", "dropped a"]);
    }

    #[test_guard::test]
    fn guard_moved_into_a_function_is_dropped_when_it_returns() {
        fn consume(_guard: Guard<'_>, log: &RefCell<Vec<String>>) {
            log.borrow_mut().push("in function".to_string());
        }
        let log = RefCell::new(Vec::new());
        let guard = Guard::new(&log, "arg");
        consume(guard, &log);
        log.borrow_mut().push("after call".to_string());
        assert_eq!(*log.borrow(), ["in function", "dropped arg", "after call"]);
    }

    #[test_guard::test]
    fn guards_in_a_vec_are_dropped_with_the_vec() {
        let log = RefCell::new(Vec::new());
        {
            let _guards = vec![Guard::new(&log, "x"), Guard::new(&log, "y")];
            assert!(log.borrow().is_empty());
        }
        let mut dropped = log.borrow().clone();
        dropped.sort();
        assert_eq!(dropped, ["dropped x", "dropped y"]);
    }

    #[test_guard::test]
    fn guards_with_the_same_name_are_logged_separately() {
        let log = RefCell::new(Vec::new());
        {
            let _a = Guard::new(&log, "same");
            let _b = Guard::new(&log, "same");
        }
        assert_eq!(*log.borrow(), ["dropped same", "dropped same"]);
    }
}
