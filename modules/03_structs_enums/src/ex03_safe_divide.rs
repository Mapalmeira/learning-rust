/// Exercise 3. Divides `a` by `b`.
///
/// Returns `None` when the division is impossible: when `b` is zero, and for `i32::MIN / -1`,
/// whose quotient does not fit in an `i32`. The quotient is rounded toward zero.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn divide_returns_the_quotient() {
        assert_eq!(safe_divide(7, 2), Some(3));
    }

    #[test_guard::test]
    fn divide_by_zero_returns_none() {
        assert_eq!(safe_divide(7, 0), None);
    }

    #[test_guard::test]
    fn divide_rounds_toward_zero() {
        let cases = [((7, 2), 3), ((-7, 2), -3), ((7, -2), -3), ((-7, -2), 3)];
        for ((a, b), expected) in cases {
            assert_eq!(safe_divide(a, b), Some(expected), "safe_divide({a}, {b})");
        }
    }

    #[test_guard::test]
    fn divide_a_smaller_number_by_a_larger_one_gives_zero() {
        assert_eq!(safe_divide(2, 7), Some(0));
    }

    #[test_guard::test]
    fn divide_zero_by_a_nonzero_number() {
        assert_eq!(safe_divide(0, 5), Some(0));
    }

    #[test_guard::test]
    fn divide_zero_by_zero_returns_none() {
        assert_eq!(safe_divide(0, 0), None);
    }

    #[test_guard::test]
    fn divide_negative_number_by_zero_returns_none() {
        assert_eq!(safe_divide(-7, 0), None);
        assert_eq!(safe_divide(i32::MIN, 0), None);
    }

    #[test_guard::test]
    fn divide_handles_the_extremes_of_i32() {
        assert_eq!(safe_divide(i32::MAX, i32::MAX), Some(1));
        assert_eq!(safe_divide(i32::MIN, 1), Some(i32::MIN));
        assert_eq!(safe_divide(i32::MIN, i32::MAX), Some(-1));
        assert_eq!(safe_divide(i32::MAX, -1), Some(-i32::MAX));
    }

    #[test_guard::test]
    fn divide_the_minimum_by_minus_one_returns_none() {
        assert_eq!(safe_divide(i32::MIN, -1), None);
    }

    #[test_guard::test]
    fn divide_next_to_the_minimum_by_minus_one_does_not_overflow() {
        assert_eq!(safe_divide(i32::MIN + 1, -1), Some(i32::MAX));
    }

    #[test_guard::test]
    fn divide_the_minimum_by_other_divisors() {
        assert_eq!(safe_divide(i32::MIN, -2), Some(1 << 30));
        assert_eq!(safe_divide(i32::MIN, 2), Some(-(1 << 30)));
    }
}
