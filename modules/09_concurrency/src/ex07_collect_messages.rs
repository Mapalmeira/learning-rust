use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 7. Starts `threads` threads; thread `i` pushes the text `"hello from <i>"` onto one shared list.
/// Returns the list sorted, because the threads finish in any order.
///
/// The list is returned without being cloned.
pub fn collect_messages(threads: usize) -> Vec<String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_thread_leaves_a_message() {
        assert_eq!(
            collect_messages(3),
            vec!["hello from 0", "hello from 1", "hello from 2"]
        );
    }

    #[test]
    fn many_threads_lose_no_message() {
        assert_eq!(collect_messages(50).len(), 50);
    }

    #[test]
    fn no_threads_no_messages() {
        assert!(collect_messages(0).is_empty());
    }
}
