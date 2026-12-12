use std::sync::mpsc;
use std::thread;

/// Exercise 8. Starts `producers` threads that share one channel. Producer `p` sends the numbers
/// `p * 1000 + 1` to `p * 1000 + per_producer`. Returns everything received, sorted.
///
/// Each producer needs its own `Sender`: clone it before spawning. The loop that receives stops only
/// when every sender is dropped, including the original one held by the main thread.
pub fn multi_producer(producers: u32, per_producer: u32) -> Vec<u32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_values_arrive() {
        assert_eq!(multi_producer(2, 3), vec![1, 2, 3, 1001, 1002, 1003]);
    }

    #[test]
    fn many_producers() {
        assert_eq!(multi_producer(20, 50).len(), 1000);
    }

    #[test]
    fn no_producers_nothing_received() {
        assert!(multi_producer(0, 10).is_empty());
    }
}
