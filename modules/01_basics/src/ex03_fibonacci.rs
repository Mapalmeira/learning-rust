/// Exercise 3. Returns the n-th Fibonacci number, where `fibonacci(0) == 0` and `fibonacci(1) == 1`.
///
/// Use a loop, not recursion. The result fits in a `u64` for `n <= 92`.
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fibonacci(n: u32) -> u64 {
        test_guard::bounded(move || super::fibonacci(n))
    }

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

    #[test]
    fn fibonacci_first_terms() {
        test_guard::bounded(|| {
            let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610];
            for (n, want) in expected.iter().enumerate() {
                assert_eq!(super::fibonacci(n as u32), *want, "n = {n}");
            }
        });
    }

    #[test]
    fn fibonacci_each_term_is_the_sum_of_the_two_before() {
        test_guard::bounded(|| {
            for n in 2..=92 {
                assert_eq!(
                    super::fibonacci(n),
                    super::fibonacci(n - 1) + super::fibonacci(n - 2),
                    "n = {n}"
                );
            }
        });
    }

    #[test]
    fn fibonacci_value_just_past_the_u32_range() {
        assert_eq!(fibonacci(48), 4_807_526_976);
    }

    #[test]
    fn fibonacci_second_largest_supported_value() {
        assert_eq!(fibonacci(91), 4_660_046_610_375_530_309);
    }

    #[test]
    fn fibonacci_twenty_and_fifty() {
        assert_eq!((fibonacci(20), fibonacci(50)), (6765, 12_586_269_025));
    }
}
