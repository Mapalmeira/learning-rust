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

    #[test]
    fn pipeline_squares_in_order() {
        assert_eq!(square_pipeline(vec![1, -2, 3]), vec![1, 4, 9]);
    }

    #[test]
    fn pipeline_of_no_input() {
        assert_eq!(square_pipeline(vec![]), Vec::<i32>::new());
    }
}
