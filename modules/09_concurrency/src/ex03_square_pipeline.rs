use std::sync::mpsc;
use std::thread;

/// Exercise 3. Squares every input in a worker thread and returns the results in the same order.
///
/// The main thread sends the inputs to the worker through a channel,
/// and the worker sends the squares back through another one.
pub fn square_pipeline(inputs: Vec<i32>) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `f` on a helper thread and fails after a few seconds instead of hanging forever.
    fn within_timeout<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(value) => value,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                panic!("the call did not finish within 5 seconds (is a sender never dropped?)")
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => match handle.join() {
                Err(payload) => std::panic::resume_unwind(payload),
                Ok(()) => unreachable!(),
            },
        }
    }

    #[test_guard::test]
    fn pipeline_squares_in_order() {
        assert_eq!(square_pipeline(vec![1, -2, 3]), vec![1, 4, 9]);
    }

    #[test_guard::test]
    fn pipeline_of_no_input() {
        assert_eq!(square_pipeline(vec![]), Vec::<i32>::new());
    }

    #[test_guard::test]
    fn pipeline_of_one_input() {
        assert_eq!(within_timeout(|| square_pipeline(vec![7])), vec![49]);
    }

    #[test_guard::test]
    fn pipeline_keeps_duplicates_and_zero() {
        assert_eq!(
            within_timeout(|| square_pipeline(vec![0, 3, 3, -3, 0])),
            vec![0, 9, 9, 9, 0]
        );
    }

    #[test_guard::test]
    fn pipeline_keeps_the_order_of_many_inputs() {
        let inputs: Vec<i32> = (-500..500).collect();
        let expected: Vec<i32> = inputs.iter().map(|x| x * x).collect();
        assert_eq!(within_timeout(move || square_pipeline(inputs)), expected);
    }

    #[test_guard::test]
    fn pipeline_handles_the_largest_square_that_fits() {
        assert_eq!(
            within_timeout(|| square_pipeline(vec![46_340, -46_340])),
            vec![2_147_395_600, 2_147_395_600]
        );
    }

    #[test_guard::test]
    fn pipeline_returns_without_hanging() {
        assert_eq!(within_timeout(|| square_pipeline(vec![2, 3])), vec![4, 9]);
    }
}
