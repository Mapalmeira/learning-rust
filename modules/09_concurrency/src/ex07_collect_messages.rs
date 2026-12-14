use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 7. Starts `threads` threads; thread `i` pushes the text `"hello from <i>"` onto one shared list.
/// Returns the list sorted, because the threads finish in any order.
/// The list is sorted as text, so `"hello from 10"` comes before `"hello from 2"`.
///
/// The list is returned without being cloned.
pub fn collect_messages(threads: usize) -> Vec<String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn every_thread_leaves_a_message() {
        assert_eq!(
            collect_messages(3),
            vec!["hello from 0", "hello from 1", "hello from 2"]
        );
    }

    #[test_guard::test]
    fn many_threads_lose_no_message() {
        assert_eq!(collect_messages(50).len(), 50);
    }

    #[test_guard::test]
    fn no_threads_no_messages() {
        assert!(collect_messages(0).is_empty());
    }

    #[test_guard::test]
    fn one_thread_leaves_one_message() {
        assert_eq!(collect_messages(1), vec!["hello from 0"]);
    }

    #[test_guard::test]
    fn messages_are_sorted_as_text() {
        let messages = collect_messages(12);
        assert_eq!(
            messages,
            vec![
                "hello from 0",
                "hello from 1",
                "hello from 10",
                "hello from 11",
                "hello from 2",
                "hello from 3",
                "hello from 4",
                "hello from 5",
                "hello from 6",
                "hello from 7",
                "hello from 8",
                "hello from 9",
            ]
        );
    }

    #[test_guard::test]
    fn messages_of_many_threads_are_all_different_and_present() {
        let mut expected: Vec<String> = (0..50).map(|i| format!("hello from {i}")).collect();
        expected.sort();
        assert_eq!(collect_messages(50), expected);
    }

    #[test_guard::test]
    fn ten_comes_before_two_in_text_order() {
        let messages = collect_messages(11);
        let ten = messages.iter().position(|m| m == "hello from 10").unwrap();
        let two = messages.iter().position(|m| m == "hello from 2").unwrap();
        assert!(ten < two, "{messages:?}");
        assert_eq!(messages.len(), 11);
    }
}
