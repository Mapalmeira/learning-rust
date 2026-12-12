use std::thread;

/// Exercise 5. Computes `0², 1², ..., (n-1)²`, each square in its own thread, and returns them in order.
///
/// Spawn all threads first and keep their handles in a `Vec`, then join them in order:
/// joining right after each spawn would run the threads one after another.
/// Each closure needs its own copy of the loop variable, which `move` gives it.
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
