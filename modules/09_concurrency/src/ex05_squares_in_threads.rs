use std::thread;

/// Exercise 5. Computes `0², 1², ..., (n-1)²`, each square in its own thread, and returns them in order.
///
/// All the threads must run at the same time: no thread is joined before the last one has been started.
pub fn squares_in_threads(n: u64) -> Vec<u64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_come_back_in_order() {
        assert_eq!(squares_in_threads(5), vec![0, 1, 4, 9, 16]);
    }

    #[test]
    fn no_threads_for_zero() {
        assert_eq!(squares_in_threads(0), Vec::<u64>::new());
    }
}
