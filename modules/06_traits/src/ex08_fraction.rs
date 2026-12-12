use std::fmt;
use std::ops::{Add, Mul};

/// A fraction `numerator / denominator`, always stored in lowest terms with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fraction {
    numerator: i64,
    denominator: i64,
}

impl Fraction {
    /// Exercise 8a. Creates the fraction `numerator / denominator` in lowest terms.
    ///
    /// Divide both parts by their greatest common divisor (review of module 1, exercise 8),
    /// and move the sign to the numerator: `Fraction::new(2, -4)` is `-1/2`.
    ///
    /// # Panics
    /// Panics when `denominator` is 0, with a message that contains `zero denominator`.
    pub fn new(numerator: i64, denominator: i64) -> Self {
        todo!()
    }
}

/// Exercise 8b. `a + b` adds two fractions: `a/b + c/d = (a*d + c*b) / (b*d)`, reduced by `new`.
impl Add for Fraction {
    type Output = Fraction;

    fn add(self, other: Fraction) -> Fraction {
        todo!()
    }
}

/// Exercise 8c. `a * b` multiplies two fractions.
impl Mul for Fraction {
    type Output = Fraction;

    fn mul(self, other: Fraction) -> Fraction {
        todo!()
    }
}

/// Exercise 8d. Prints `3/4`, or only the numerator when the denominator is 1, such as `2`.
impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_is_reduced() {
        assert_eq!(Fraction::new(6, 8), Fraction::new(3, 4));
        assert_eq!(Fraction::new(6, 8).to_string(), "3/4");
    }

    #[test]
    fn sign_moves_to_the_numerator() {
        assert_eq!(Fraction::new(2, -4).to_string(), "-1/2");
        assert_eq!(Fraction::new(-2, -4).to_string(), "1/2");
    }

    #[test]
    fn zero_is_printed_as_zero() {
        assert_eq!(Fraction::new(0, 5).to_string(), "0");
    }

    #[test]
    fn fractions_add() {
        assert_eq!((Fraction::new(1, 2) + Fraction::new(1, 3)).to_string(), "5/6");
        assert_eq!((Fraction::new(1, 2) + Fraction::new(1, 2)).to_string(), "1");
    }

    #[test]
    fn fractions_multiply() {
        assert_eq!((Fraction::new(2, 3) * Fraction::new(3, 4)).to_string(), "1/2");
    }

    #[test]
    #[should_panic(expected = "zero denominator")]
    fn zero_denominator_panics() {
        Fraction::new(1, 0);
    }
}
