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

    #[test]
    fn display_not_a_number() {
        assert_eq!(AgeError::NotANumber.to_string(), "not a number");
    }

    #[test]
    fn display_negative() {
        assert_eq!(AgeError::Negative.to_string(), "age cannot be negative");
    }

    #[test]
    fn display_too_old() {
        assert_eq!(
            AgeError::TooOld(200).to_string(),
            "200 is above the maximum age of 150"
        );
    }
}
