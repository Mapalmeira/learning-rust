/// Exercise 7. Returns `n!`, the product `1 * 2 * ... * n`. By definition `0!` is `1`.
///
/// Practice: a `for` loop over a range and a mutable accumulator, as in exercise 3.
/// `20!` is the largest factorial that fits in a `u64`.
///
/// # Panics
/// Panics when `n` is above 20, with a message that contains `n <= 20`.
pub fn factorial(n: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_zero_is_one() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn factorial_of_five() {
        assert_eq!(factorial(5), 120);
    }

    #[test]
    fn factorial_of_twenty() {
        assert_eq!(factorial(20), 2_432_902_008_176_640_000);
    }

    #[test]
    #[should_panic(expected = "n <= 20")]
    fn factorial_rejects_twenty_one() {
        factorial(21);
    }
}
