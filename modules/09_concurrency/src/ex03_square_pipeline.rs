use std::sync::mpsc;
use std::thread;

/// Exercise 3. Squares every input in a worker thread and returns the results in the same order.
///
/// The main thread sends the inputs through one channel; the worker receives them,
/// and sends each square back through a second channel. A receiver stops waiting once
/// every sender is dropped, so drop the main thread's sender after sending the last input.
pub fn square_pipeline(inputs: Vec<i32>) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_squares_in_order() {
        assert_eq!(square_pipeline(vec![1, -2, 3]), vec![1, 4, 9]);
    }

    #[test]
    fn pipeline_of_no_input() {
        assert_eq!(square_pipeline(vec![]), Vec::<i32>::new());
    }
}
