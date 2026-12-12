use std::cell::RefCell;
use std::rc::Rc;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
