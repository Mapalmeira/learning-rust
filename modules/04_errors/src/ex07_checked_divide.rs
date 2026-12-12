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
///
/// Check the two cases yourself, or look at `i32::checked_div`, which returns `None` for both.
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

    #[test]
    fn divide_truncates_towards_zero() {
        assert_eq!((checked_divide(7, 2), checked_divide(-7, 2)), (Ok(3), Ok(-3)));
    }

    #[test]
    fn divide_by_zero_is_an_error() {
        assert_eq!(checked_divide(1, 0), Err(DivideError::DivideByZero));
    }

    #[test]
    fn smallest_number_by_minus_one_overflows() {
        assert_eq!(checked_divide(i32::MIN, -1), Err(DivideError::Overflow));
    }

    #[test]
    fn divide_errors_are_printable() {
        assert_eq!(
            (DivideError::DivideByZero.to_string(), DivideError::Overflow.to_string()),
            ("division by zero".to_string(), "division overflowed".to_string())
        );
    }
}
