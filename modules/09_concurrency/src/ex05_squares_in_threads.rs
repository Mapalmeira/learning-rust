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

    #[test_guard::test]
    fn squares_come_back_in_order() {
        assert_eq!(squares_in_threads(5), vec![0, 1, 4, 9, 16]);
    }

    #[test_guard::test]
    fn no_threads_for_zero() {
        assert_eq!(squares_in_threads(0), Vec::<u64>::new());
    }

    #[test_guard::test]
    fn one_square_is_zero() {
        assert_eq!(squares_in_threads(1), vec![0]);
    }

    #[test_guard::test]
    fn two_squares() {
        assert_eq!(squares_in_threads(2), vec![0, 1]);
    }

    #[test_guard::test]
    fn last_square_is_of_n_minus_one() {
        let squares = squares_in_threads(10);
        assert_eq!(squares.len(), 10);
        assert_eq!(squares.last(), Some(&81));
    }

    #[test_guard::test]
    fn many_squares_in_order() {
        let expected: Vec<u64> = (0..300).map(|i| i * i).collect();
        assert_eq!(squares_in_threads(300), expected);
    }
}
