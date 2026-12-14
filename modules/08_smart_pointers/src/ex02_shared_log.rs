use std::cell::RefCell;
use std::rc::Rc;

/// A list of messages shared by several owners.
///
/// All handles of a log see the same messages.
pub struct SharedLog {
    entries: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    /// Exercise 2a. Creates a log with no message and a single owner.
    pub fn new() -> Self {
        todo!()
    }

    /// Exercise 2b. Returns a new handle to the same list.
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

    #[test_guard::test]
    fn new_log_has_one_handle_and_no_entries() {
        let log = SharedLog::new();
        assert_eq!((log.handle_count(), log.entries()), (1, vec![]));
    }

    #[test_guard::test]
    fn handles_share_the_same_entries() {
        let log = SharedLog::new();
        let other = log.handle();
        other.log("from other");
        assert_eq!(log.entries(), vec!["from other"]);
    }

    #[test_guard::test]
    fn handle_count_grows_with_each_handle() {
        let log = SharedLog::new();
        let _other = log.handle();
        assert_eq!(log.handle_count(), 2);
    }

    #[test_guard::test]
    fn handle_count_shrinks_when_a_handle_is_dropped() {
        let log = SharedLog::new();
        let other = log.handle();
        drop(other);
        assert_eq!(log.handle_count(), 1);
    }

    #[test_guard::test]
    fn entries_are_oldest_first() {
        let log = SharedLog::new();
        log.log("one");
        log.log("two");
        log.log("three");
        assert_eq!(log.entries(), vec!["one", "two", "three"]);
    }

    #[test_guard::test]
    fn messages_from_different_handles_keep_the_global_order() {
        let log = SharedLog::new();
        let other = log.handle();
        log.log("a");
        other.log("b");
        log.log("c");
        assert_eq!(other.entries(), vec!["a", "b", "c"]);
        assert_eq!(log.entries(), vec!["a", "b", "c"]);
    }

    #[test_guard::test]
    fn handle_sees_messages_logged_before_it_was_created() {
        let log = SharedLog::new();
        log.log("early");
        let other = log.handle();
        assert_eq!(other.entries(), vec!["early"]);
    }

    #[test_guard::test]
    fn entries_returns_a_copy() {
        let log = SharedLog::new();
        log.log("kept");
        let mut copy = log.entries();
        copy.push("local".to_string());
        copy[0].push('!');
        assert_eq!(log.entries(), vec!["kept"]);
    }

    #[test_guard::test]
    fn entries_taken_earlier_do_not_change_later() {
        let log = SharedLog::new();
        log.log("a");
        let before = log.entries();
        log.log("b");
        assert_eq!(before, vec!["a"]);
    }

    #[test_guard::test]
    fn empty_and_non_ascii_messages_are_stored_exactly() {
        let log = SharedLog::new();
        log.log("");
        log.log("  spaced  ");
        log.log("héllo wörld ✓");
        assert_eq!(log.entries(), vec!["", "  spaced  ", "héllo wörld ✓"]);
    }

    #[test_guard::test]
    fn equal_messages_are_all_kept() {
        let log = SharedLog::new();
        log.log("same");
        log.log("same");
        assert_eq!(log.entries(), vec!["same", "same"]);
    }

    #[test_guard::test]
    fn handle_count_is_the_same_from_every_handle() {
        let log = SharedLog::new();
        let second = log.handle();
        let third = second.handle();
        assert_eq!(
            (
                log.handle_count(),
                second.handle_count(),
                third.handle_count()
            ),
            (3, 3, 3)
        );
    }

    #[test_guard::test]
    fn handle_count_does_not_change_when_logging_or_reading() {
        let log = SharedLog::new();
        let _other = log.handle();
        log.log("x");
        let _ = log.entries();
        assert_eq!(log.handle_count(), 2);
    }

    #[test_guard::test]
    fn separate_logs_are_independent() {
        let first = SharedLog::new();
        let second = SharedLog::new();
        first.log("only in first");
        assert_eq!(second.entries(), Vec::<String>::new());
        assert_eq!((first.handle_count(), second.handle_count()), (1, 1));
    }

    #[test_guard::test]
    fn entries_survive_when_the_original_handle_is_dropped() {
        let log = SharedLog::new();
        let other = log.handle();
        log.log("kept");
        drop(log);
        assert_eq!(other.entries(), vec!["kept"]);
        assert_eq!(other.handle_count(), 1);
    }

    #[test_guard::test]
    fn dropping_one_of_three_handles_leaves_two() {
        let log = SharedLog::new();
        let second = log.handle();
        let third = log.handle();
        drop(second);
        assert_eq!(log.handle_count(), 2);
        drop(third);
        assert_eq!(log.handle_count(), 1);
    }
}
