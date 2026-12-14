use std::fmt;

/// Why an integer division failed.
#[derive(Debug, PartialEq)]
pub enum DivideError {
    /// The divisor is zero.
    DivideByZero,
    /// The result does not fit in an `i32`. This only happens for `i32::MIN / -1`.
    Overflow,
}

/// Exercise 7a. Divides `a` by `b`, reporting why the division is impossible.
pub fn checked_divide(a: i32, b: i32) -> Result<i32, DivideError> {
    todo!()
}

/// Exercise 7b. Prints `division by zero` or `division overflowed`.
impl fmt::Display for DivideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn divide_truncates_towards_zero() {
        assert_eq!(
            (checked_divide(7, 2), checked_divide(-7, 2)),
            (Ok(3), Ok(-3))
        );
    }

    #[test_guard::test]
    fn divide_by_zero_is_an_error() {
        assert_eq!(checked_divide(1, 0), Err(DivideError::DivideByZero));
    }

    #[test_guard::test]
    fn smallest_number_by_minus_one_overflows() {
        assert_eq!(checked_divide(i32::MIN, -1), Err(DivideError::Overflow));
    }

    #[test_guard::test]
    fn divide_errors_are_printable() {
        assert_eq!(
            (
                DivideError::DivideByZero.to_string(),
                DivideError::Overflow.to_string()
            ),
            (
                "division by zero".to_string(),
                "division overflowed".to_string()
            )
        );
    }

    #[test_guard::test]
    fn divide_exact_results() {
        let cases = [
            (6, 3, 2),
            (0, 5, 0),
            (0, -5, 0),
            (5, 1, 5),
            (5, -1, -5),
            (-5, -1, 5),
            (-6, 3, -2),
            (6, -3, -2),
            (-6, -3, 2),
        ];
        for (a, b, expected) in cases {
            assert_eq!(checked_divide(a, b), Ok(expected), "{a} / {b}");
        }
    }

    #[test_guard::test]
    fn divide_truncates_towards_zero_for_every_sign() {
        let cases = [
            (7, 2, 3),
            (-7, 2, -3),
            (7, -2, -3),
            (-7, -2, 3),
            (1, 2, 0),
            (-1, 2, 0),
            (1, -2, 0),
        ];
        for (a, b, expected) in cases {
            assert_eq!(checked_divide(a, b), Ok(expected), "{a} / {b}");
        }
    }

    #[test_guard::test]
    fn divide_by_zero_wins_for_every_dividend() {
        for a in [0, 1, -1, i32::MAX, i32::MIN] {
            assert_eq!(
                checked_divide(a, 0),
                Err(DivideError::DivideByZero),
                "{a} / 0"
            );
        }
    }

    #[test_guard::test]
    fn largest_number_by_minus_one_does_not_overflow() {
        assert_eq!(checked_divide(i32::MAX, -1), Ok(-i32::MAX));
    }

    #[test_guard::test]
    fn smallest_number_by_other_divisors_does_not_overflow() {
        assert_eq!(checked_divide(i32::MIN, 1), Ok(i32::MIN));
        assert_eq!(checked_divide(i32::MIN, 2), Ok(-1_073_741_824));
        assert_eq!(checked_divide(i32::MIN, i32::MIN), Ok(1));
        assert_eq!(checked_divide(i32::MIN, i32::MAX), Ok(-1));
    }

    #[test_guard::test]
    fn divide_by_the_extremes() {
        assert_eq!(checked_divide(1, i32::MIN), Ok(0));
        assert_eq!(checked_divide(i32::MAX, i32::MAX), Ok(1));
        assert_eq!(checked_divide(-1, i32::MIN), Ok(0));
    }

    #[test_guard::test]
    fn divide_by_zero_message() {
        assert_eq!(DivideError::DivideByZero.to_string(), "division by zero");
    }

    #[test_guard::test]
    fn overflow_message() {
        assert_eq!(DivideError::Overflow.to_string(), "division overflowed");
    }
}
