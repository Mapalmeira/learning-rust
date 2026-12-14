/// Exercise 8. Returns the greatest common divisor of `a` and `b`.
///
/// By convention `gcd(0, 0)` is `0` and `gcd(n, 0)` is `n`.
pub fn gcd(a: u64, b: u64) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gcd(a: u64, b: u64) -> u64 {
        test_guard::bounded(move || super::gcd(a, b))
    }

    #[test]
    fn gcd_of_twelve_and_eighteen() {
        assert_eq!(gcd(12, 18), 6);
    }

    #[test]
    fn gcd_does_not_depend_on_the_order() {
        assert_eq!(gcd(18, 12), gcd(12, 18));
    }

    #[test]
    fn gcd_of_coprime_numbers_is_one() {
        assert_eq!(gcd(17, 5), 1);
    }

    #[test]
    fn gcd_with_zero() {
        assert_eq!((gcd(7, 0), gcd(0, 7), gcd(0, 0)), (7, 7, 0));
    }

    #[test]
    fn gcd_matches_a_naive_oracle_for_small_numbers() {
        test_guard::bounded(|| {
            for a in 0..=40u64 {
                for b in 0..=40u64 {
                    let expected = (1..=a.max(b))
                        .filter(|d| a % d == 0 && b % d == 0)
                        .max()
                        .unwrap_or(0);
                    assert_eq!(super::gcd(a, b), expected, "a = {a}, b = {b}");
                }
            }
        });
    }

    #[test]
    fn gcd_when_one_number_divides_the_other() {
        assert_eq!((gcd(10, 100), gcd(100, 10), gcd(1, 9)), (10, 10, 1));
    }

    #[test]
    fn gcd_of_equal_numbers_is_that_number() {
        assert_eq!((gcd(1, 1), gcd(42, 42)), (1, 42));
    }

    #[test]
    fn gcd_of_the_largest_u64_values() {
        assert_eq!(gcd(u64::MAX, u64::MAX), u64::MAX);
        assert_eq!(gcd(u64::MAX, 0), u64::MAX);
        assert_eq!(gcd(0, u64::MAX), u64::MAX);
        assert_eq!(gcd(u64::MAX, 1), 1);
        assert_eq!(gcd(u64::MAX, u64::MAX - 1), 1);
    }

    #[test]
    fn gcd_of_large_powers_of_two() {
        assert_eq!(gcd(1 << 63, 1 << 62), 1 << 62);
    }

    #[test]
    fn gcd_of_large_consecutive_fibonacci_numbers_is_one() {
        assert_eq!(
            gcd(12_200_160_415_121_876_738, 7_540_113_804_746_346_429),
            1
        );
    }

    #[test]
    fn gcd_of_large_numbers_with_a_large_common_factor() {
        let g = 3_000_000_019_u64;
        assert_eq!(gcd(g * 1_000_003, g * 999_983), g);
    }
}
