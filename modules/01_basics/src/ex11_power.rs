/// Exercise 11. Returns `base` raised to the power `exp`, so `power(2, 10)` is `1024`.
///
/// Do not call `i64::pow`: write the computation yourself. Any number to the power 0 is 1.
pub fn power(base: i64, exp: u32) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power(base: i64, exp: u32) -> i64 {
        test_guard::bounded(move || super::power(base, exp))
    }

    #[test]
    fn power_of_two() {
        assert_eq!(power(2, 10), 1024);
    }

    #[test]
    fn power_zero_is_one() {
        assert_eq!((power(5, 0), power(0, 0)), (1, 1));
    }

    #[test]
    fn negative_base_alternates_sign() {
        assert_eq!((power(-3, 3), power(-3, 4)), (-27, 81));
    }

    #[test]
    fn power_of_one_to_any_exponent_is_one() {
        assert_eq!((power(1, 1), power(1, 1_000_000)), (1, 1));
    }

    #[test]
    fn power_of_minus_one_alternates() {
        assert_eq!((power(-1, 1_000_000), power(-1, 1_000_001)), (1, -1));
    }

    #[test]
    fn power_of_zero_to_a_positive_exponent_is_zero() {
        assert_eq!((power(0, 1), power(0, 5)), (0, 0));
    }

    #[test]
    fn power_with_exponent_one_returns_the_base() {
        assert_eq!(
            (
                power(7, 1),
                power(-7, 1),
                power(i64::MAX, 1),
                power(i64::MIN, 1)
            ),
            (7, -7, i64::MAX, i64::MIN)
        );
    }

    #[test]
    fn power_largest_results_that_fit_for_positive_bases() {
        assert_eq!(power(2, 62), 4_611_686_018_427_387_904);
        assert_eq!(power(3, 39), 4_052_555_153_018_976_267);
        assert_eq!(power(10, 18), 1_000_000_000_000_000_000);
    }

    #[test]
    fn power_result_is_exactly_i64_min() {
        assert_eq!(power(-2, 63), i64::MIN);
    }

    #[test]
    fn power_negative_base_with_large_results() {
        assert_eq!(power(-10, 18), 1_000_000_000_000_000_000);
        assert_eq!(power(-10, 17), -100_000_000_000_000_000);
        assert_eq!(power(-3, 39), -4_052_555_153_018_976_267);
    }

    #[test]
    fn power_matches_repeated_multiplication_for_small_values() {
        test_guard::bounded(|| {
            for base in -6..=6i64 {
                let mut expected = 1;
                for exp in 0..=12u32 {
                    assert_eq!(
                        super::power(base, exp),
                        expected,
                        "base = {base}, exp = {exp}"
                    );
                    expected *= base;
                }
            }
        });
    }
}
