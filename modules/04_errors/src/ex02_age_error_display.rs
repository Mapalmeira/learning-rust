use std::fmt;

use crate::AgeError;

/// Exercise 2. Makes `AgeError` printable for humans.
///
/// The messages are `not a number`, `age cannot be negative` and `<n> is above the maximum age of 150`.
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn display_not_a_number() {
        assert_eq!(AgeError::NotANumber.to_string(), "not a number");
    }

    #[test_guard::test]
    fn display_negative() {
        assert_eq!(AgeError::Negative.to_string(), "age cannot be negative");
    }

    #[test_guard::test]
    fn display_too_old() {
        assert_eq!(
            AgeError::TooOld(200).to_string(),
            "200 is above the maximum age of 150"
        );
    }

    #[test_guard::test]
    fn display_too_old_shows_the_rejected_number() {
        assert_eq!(
            AgeError::TooOld(151).to_string(),
            "151 is above the maximum age of 150"
        );
    }

    #[test_guard::test]
    fn display_too_old_shows_a_huge_number_in_full() {
        assert_eq!(
            AgeError::TooOld(i64::MAX).to_string(),
            "9223372036854775807 is above the maximum age of 150"
        );
    }

    #[test_guard::test]
    fn display_works_through_format_macro() {
        assert_eq!(
            format!("error: {}", AgeError::Negative),
            "error: age cannot be negative"
        );
    }
}
