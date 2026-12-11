//! Module 1: variables, types, functions and control flow.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p basics`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

/// Exercise 1. Converts degrees Celsius to degrees Fahrenheit.
///
/// The formula is `f = c * 9 / 5 + 32`, so `100.0` becomes `212.0`.
/// Rust never converts between numeric types implicitly: `9 / 5` on integers is `1`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

/// Exercise 2. Returns the FizzBuzz word for `n`.
///
/// Multiples of 15 give `"FizzBuzz"`, multiples of 3 give `"Fizz"`,
/// multiples of 5 give `"Buzz"`, and every other number gives its decimal text.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// Exercise 3. Returns the n-th Fibonacci number, where `fibonacci(0) == 0` and `fibonacci(1) == 1`.
///
/// Use a loop, not recursion. The result fits in a `u64` for `n <= 92`.
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}

/// Exercise 4. Returns `true` when `n` is a prime number.
///
/// `0` and `1` are not prime. Trial division up to the square root of `n` is enough.
/// Beware: `d * d` overflows a `u32` for large `n`, so do the arithmetic in a wider type.
pub fn is_prime(n: u32) -> bool {
    todo!()
}

/// Exercise 5. Counts the steps the Collatz sequence needs to reach 1.
///
/// Each step maps an even `n` to `n / 2` and an odd `n` to `3 * n + 1`.
/// For example `6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1` takes 8 steps.
///
/// # Panics
/// Panics when `n` is 0, because the sequence never reaches 1.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_boiling_point() {
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn celsius_freezing_point() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
    }

    #[test]
    fn celsius_below_zero() {
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn fizzbuzz_multiple_of_three() {
        assert_eq!(fizzbuzz(9), "Fizz");
    }

    #[test]
    fn fizzbuzz_multiple_of_five() {
        assert_eq!(fizzbuzz(10), "Buzz");
    }

    #[test]
    fn fizzbuzz_multiple_of_fifteen() {
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test]
    fn fizzbuzz_plain_number() {
        assert_eq!(fizzbuzz(7), "7");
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
    fn prime_rejects_zero_and_one() {
        assert!(!is_prime(0) && !is_prime(1));
    }

    #[test]
    fn prime_accepts_two() {
        assert!(is_prime(2));
    }

    #[test]
    fn prime_rejects_composite() {
        assert!(!is_prime(91));
    }

    #[test]
    fn prime_rejects_square_of_a_prime() {
        assert!(!is_prime(9) && !is_prime(49));
    }

    #[test]
    fn prime_accepts_largest_u32_prime() {
        assert!(is_prime(4_294_967_291));
    }

    #[test]
    fn collatz_of_one_takes_no_steps() {
        assert_eq!(collatz_steps(1), 0);
    }

    #[test]
    fn collatz_of_six() {
        assert_eq!(collatz_steps(6), 8);
    }

    #[test]
    fn collatz_of_twenty_seven() {
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    #[should_panic(expected = "n >= 1")]
    fn collatz_rejects_zero() {
        collatz_steps(0);
    }
}
