/// Exercise 3. Returns the n-th Fibonacci number, where `fibonacci(0) == 0` and `fibonacci(1) == 1`.
///
/// Use a loop, not recursion. The result fits in a `u64` for `n <= 92`.
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci_base_cases() {
        assert_eq!((fibonacci(0), fibonacci(1)), (0, 1));
    }

    #[test]
    fn fibonacci_small_value() {
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn fibonacci_largest_supported_value() {
        assert_eq!(fibonacci(92), 7_540_113_804_746_346_429);
    }
}
