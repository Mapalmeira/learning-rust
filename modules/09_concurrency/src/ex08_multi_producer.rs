use std::sync::mpsc;
use std::thread;

/// Exercise 8. Starts `producers` threads that share one channel. Producer `p` sends the numbers
/// `p * 1000 + 1` to `p * 1000 + per_producer`. Returns everything received, sorted.
pub fn multi_producer(producers: u32, per_producer: u32) -> Vec<u32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `f` on a helper thread and fails after a few seconds instead of hanging forever.

    #[test_guard::test]
    fn all_values_arrive() {
        assert_eq!(multi_producer(2, 3), vec![1, 2, 3, 1001, 1002, 1003]);
    }

    #[test_guard::test]
    fn many_producers() {
        assert_eq!(multi_producer(20, 50).len(), 1000);
    }

    #[test_guard::test]
    fn no_producers_nothing_received() {
        assert!(multi_producer(0, 10).is_empty());
    }

    #[test_guard::test]
    fn one_producer_with_one_value() {
        assert_eq!(multi_producer(1, 1), vec![1]);
    }

    #[test_guard::test]
    fn producers_that_send_nothing() {
        assert!(multi_producer(3, 0).is_empty());
    }

    #[test_guard::test]
    fn two_producers_with_one_value_each() {
        assert_eq!(multi_producer(2, 1), vec![1, 1001]);
    }

    #[test_guard::test]
    fn values_of_three_producers_are_sorted() {
        assert_eq!(multi_producer(3, 2), vec![1, 2, 1001, 1002, 2001, 2002]);
    }

    #[test_guard::test]
    fn many_producers_deliver_every_value_once() {
        let mut expected = Vec::new();
        for p in 0..20 {
            for k in 1..=50 {
                expected.push(p * 1000 + k);
            }
        }
        assert_eq!(multi_producer(20, 50), expected);
    }

    #[test_guard::test]
    fn no_producers_and_no_values() {
        assert!(multi_producer(0, 0).is_empty());
    }
}
