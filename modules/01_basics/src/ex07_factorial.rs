/// Exercise 7. Returns `n!`, the product `1 * 2 * ... * n`. By definition `0!` is `1`.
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

    fn factorial(n: u32) -> u64 {
        test_guard::bounded(move || super::factorial(n))
    }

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

    #[test]
    fn factorial_of_one_and_two() {
        assert_eq!((factorial(1), factorial(2)), (1, 2));
    }

    #[test]
    fn factorial_of_ten() {
        assert_eq!(factorial(10), 3_628_800);
    }

    #[test]
    fn factorial_values_around_the_u32_limit() {
        // 12! is the largest factorial that fits in a u32, 13! no longer does.
        assert_eq!(factorial(12), 479_001_600);
        assert_eq!(factorial(13), 6_227_020_800);
    }

    #[test]
    fn factorial_of_nineteen() {
        assert_eq!(factorial(19), 121_645_100_408_832_000);
    }

    #[test]
    fn factorial_each_value_is_n_times_the_previous() {
        test_guard::bounded(|| {
            for n in 1..=20 {
                assert_eq!(
                    super::factorial(n),
                    n as u64 * super::factorial(n - 1),
                    "n = {n}"
                );
            }
        });
    }

    #[test]
    #[should_panic(expected = "n <= 20")]
    fn factorial_rejects_twenty_two() {
        factorial(22);
    }

    #[test]
    #[should_panic(expected = "n <= 20")]
    fn factorial_rejects_the_largest_u32() {
        factorial(u32::MAX);
    }
}
