//! Module 8: `Box`, `Rc`, `RefCell` and `Drop`.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p smart_pointers`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

/// A binary search tree of distinct integers.
///
/// Smaller values go to the left of a node and larger values to the right.
/// A node cannot contain itself directly, because its size would be infinite.
/// `Box` stores the child on the heap and gives the node a fixed size.
#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<Node>>,
}

impl Bst {
    /// Creates an empty tree.
    pub fn new() -> Self {
        Bst { root: None }
    }

    /// Exercise 1a. Adds `value` to the tree and returns `true`.
    /// Returns `false` and leaves the tree unchanged when `value` is already present.
    ///
    /// Hint: write a recursive helper that takes `&mut Option<Box<Node>>`,
    /// the slot where a node lives or where a new node can be placed.
    pub fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1b. Returns `true` when `value` is in the tree.
    pub fn contains(&self, value: i32) -> bool {
        todo!()
    }

    /// Exercise 1c. Returns all values in ascending order.
    ///
    /// Visit the left subtree, then the node, then the right subtree.
    pub fn in_order(&self) -> Vec<i32> {
        todo!()
    }
}

/// A list of messages shared by several owners.
///
/// Cloning a handle does not copy the messages. All handles point to the same list.
/// `Rc` counts the owners and frees the list when the last one is gone.
/// `RefCell` allows changing the list through a shared `&` reference,
/// checking the borrowing rules at run time instead of compile time.
pub struct SharedLog {
    entries: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    /// Exercise 2a. Creates a log with no message and a single owner.
    pub fn new() -> Self {
        todo!()
    }

    /// Exercise 2b. Returns a new handle to the same list. Use `Rc::clone`.
    pub fn handle(&self) -> SharedLog {
        todo!()
    }

    /// Exercise 2c. Appends `message`. Every handle sees the new message.
    pub fn log(&self, message: &str) {
        todo!()
    }

    /// Exercise 2d. Returns a copy of all messages, oldest first.
    pub fn entries(&self) -> Vec<String> {
        todo!()
    }

    /// Exercise 2e. Returns how many handles point to the list, this one included.
    pub fn handle_count(&self) -> usize {
        todo!()
    }
}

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

    fn tree_with(values: &[i32]) -> Bst {
        let mut tree = Bst::new();
        for &value in values {
            tree.insert(value);
        }
        tree
    }

    #[test]
    fn insert_reports_a_new_value() {
        assert!(Bst::new().insert(5));
    }

    #[test]
    fn insert_reports_a_duplicate() {
        let mut tree = tree_with(&[5]);
        assert!(!tree.insert(5));
    }

    #[test]
    fn contains_finds_inserted_values() {
        let tree = tree_with(&[5, 3, 8]);
        assert!(tree.contains(3) && tree.contains(8));
    }

    #[test]
    fn contains_rejects_missing_values() {
        let tree = tree_with(&[5, 3, 8]);
        assert!(!tree.contains(4));
    }

    #[test]
    fn empty_tree_contains_nothing() {
        assert!(!Bst::new().contains(1));
    }

    #[test]
    fn in_order_is_sorted() {
        let tree = tree_with(&[5, 3, 8, 1, 4, 9]);
        assert_eq!(tree.in_order(), vec![1, 3, 4, 5, 8, 9]);
    }

    #[test]
    fn in_order_skips_duplicates() {
        let tree = tree_with(&[2, 1, 2, 1]);
        assert_eq!(tree.in_order(), vec![1, 2]);
    }

    #[test]
    fn in_order_of_empty_tree() {
        assert_eq!(Bst::new().in_order(), Vec::<i32>::new());
    }

    #[test]
    fn new_log_has_one_handle_and_no_entries() {
        let log = SharedLog::new();
        assert_eq!((log.handle_count(), log.entries()), (1, vec![]));
    }

    #[test]
    fn handles_share_the_same_entries() {
        let log = SharedLog::new();
        let other = log.handle();
        other.log("from other");
        assert_eq!(log.entries(), vec!["from other"]);
    }

    #[test]
    fn handle_count_grows_with_each_handle() {
        let log = SharedLog::new();
        let _other = log.handle();
        assert_eq!(log.handle_count(), 2);
    }

    #[test]
    fn handle_count_shrinks_when_a_handle_is_dropped() {
        let log = SharedLog::new();
        let other = log.handle();
        drop(other);
        assert_eq!(log.handle_count(), 1);
    }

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
