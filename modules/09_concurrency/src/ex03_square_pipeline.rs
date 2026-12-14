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
        assert_eq!(square_pipeline(vec![7]), vec![49]);
    }

    #[test_guard::test]
    fn pipeline_keeps_duplicates_and_zero() {
        assert_eq!(square_pipeline(vec![0, 3, 3, -3, 0]), vec![0, 9, 9, 9, 0]);
    }

    #[test_guard::test]
    fn pipeline_keeps_the_order_of_many_inputs() {
        let inputs: Vec<i32> = (-500..500).collect();
        let expected: Vec<i32> = inputs.iter().map(|x| x * x).collect();
        assert_eq!(square_pipeline(inputs), expected);
    }

    #[test_guard::test]
    fn pipeline_handles_the_largest_square_that_fits() {
        assert_eq!(
            square_pipeline(vec![46_340, -46_340]),
            vec![2_147_395_600, 2_147_395_600]
        );
    }

    #[test_guard::test]
    fn pipeline_returns_without_hanging() {
        assert_eq!(square_pipeline(vec![2, 3]), vec![4, 9]);
    }
}
