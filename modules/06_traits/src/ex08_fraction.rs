use std::fmt;
use std::ops::{Add, Mul};

/// A fraction `numerator / denominator`, always stored in lowest terms with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fraction {
    numerator: i64,
    denominator: i64,
}

impl Fraction {
    /// Exercise 8a. Creates the fraction `numerator / denominator`; `Fraction::new(2, -4)` is `-1/2`. Zero is stored as `0/1`.
    ///
    /// # Panics
    /// Panics when `denominator` is 0, with a message that contains `zero denominator`.
    pub fn new(numerator: i64, denominator: i64) -> Self {
        todo!()
    }
}

/// Exercise 8b. `a + b` adds two fractions. The result is in lowest terms.
///
/// Operands are small enough that no product used by the arithmetic overflows an `i64`.
impl Add for Fraction {
    type Output = Fraction;

    fn add(self, other: Fraction) -> Fraction {
        todo!()
    }
}

/// Exercise 8c. `a * b` multiplies two fractions. The result is in lowest terms.
///
/// Operands are small enough that no product used by the arithmetic overflows an `i64`.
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

    fn fr(n: i64, d: i64) -> Fraction {
        Fraction::new(n, d)
    }

    #[test_guard::test]
    fn fraction_is_reduced() {
        assert_eq!(Fraction::new(6, 8), Fraction::new(3, 4));
        assert_eq!(Fraction::new(6, 8).to_string(), "3/4");
    }

    #[test_guard::test]
    fn sign_moves_to_the_numerator() {
        assert_eq!(Fraction::new(2, -4).to_string(), "-1/2");
        assert_eq!(Fraction::new(-2, -4).to_string(), "1/2");
    }

    #[test_guard::test]
    fn zero_is_printed_as_zero() {
        assert_eq!(Fraction::new(0, 5).to_string(), "0");
    }

    #[test_guard::test]
    fn fractions_add() {
        assert_eq!(
            (Fraction::new(1, 2) + Fraction::new(1, 3)).to_string(),
            "5/6"
        );
        assert_eq!((Fraction::new(1, 2) + Fraction::new(1, 2)).to_string(), "1");
    }

    #[test_guard::test]
    fn fractions_multiply() {
        assert_eq!(
            (Fraction::new(2, 3) * Fraction::new(3, 4)).to_string(),
            "1/2"
        );
    }

    #[test_guard::test]
    #[should_panic(expected = "zero denominator")]
    fn zero_denominator_panics() {
        Fraction::new(1, 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "zero denominator")]
    fn zero_over_zero_panics() {
        Fraction::new(0, 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "zero denominator")]
    fn negative_numerator_over_zero_panics() {
        Fraction::new(-3, 0);
    }

    #[test_guard::test]
    fn new_reduces_to_lowest_terms() {
        let cases = [
            ((6, 8), "3/4"),
            ((10, 5), "2"),
            ((7, 7), "1"),
            ((12, 18), "2/3"),
            ((5, 1), "5"),
            ((1, 3), "1/3"),
            ((7, 13), "7/13"),
            ((100, 75), "4/3"),
            ((9, 12), "3/4"),
        ];
        for ((n, d), expected) in cases {
            assert_eq!(fr(n, d).to_string(), expected, "new({n}, {d})");
        }
    }

    #[test_guard::test]
    fn new_keeps_the_sign_on_the_numerator_for_all_sign_combinations() {
        let cases = [
            ((3, 4), "3/4"),
            ((-3, 4), "-3/4"),
            ((3, -4), "-3/4"),
            ((-3, -4), "3/4"),
            ((-6, 3), "-2"),
            ((6, -3), "-2"),
            ((-6, -3), "2"),
        ];
        for ((n, d), expected) in cases {
            assert_eq!(fr(n, d).to_string(), expected, "new({n}, {d})");
        }
    }

    #[test_guard::test]
    fn equivalent_fractions_are_equal() {
        assert_eq!(fr(1, 2), fr(2, 4));
        assert_eq!(fr(1, 2), fr(-3, -6));
        assert_eq!(fr(-1, 2), fr(1, -2));
        assert_eq!(fr(-1, 2), fr(3, -6));
        assert_ne!(fr(1, 2), fr(-1, 2));
        assert_ne!(fr(1, 2), fr(1, 3));
    }

    #[test_guard::test]
    fn every_form_of_zero_is_the_same_fraction() {
        assert_eq!(fr(0, 5), fr(0, 1));
        assert_eq!(fr(0, 5), fr(0, -7));
        assert_eq!(fr(0, -3).to_string(), "0");
    }

    #[test_guard::test]
    fn new_handles_large_values() {
        assert_eq!(fr(i64::MAX, i64::MAX), fr(1, 1));
        assert_eq!(fr(i64::MAX, -i64::MAX).to_string(), "-1");
        assert_eq!(fr(-i64::MAX, i64::MAX).to_string(), "-1");
        assert_eq!(fr(i64::MAX, 1).to_string(), "9223372036854775807");
        assert_eq!(fr(-i64::MAX, 1).to_string(), "-9223372036854775807");
        assert_eq!(fr(i64::MAX - 1, 2).to_string(), "4611686018427387903");
        assert_eq!(
            fr(i64::MAX, i64::MAX - 1).to_string(),
            "9223372036854775807/9223372036854775806"
        );
        assert_eq!(fr(1, i64::MAX).to_string(), "1/9223372036854775807");
        assert_eq!(fr(1, -i64::MAX).to_string(), "-1/9223372036854775807");
        assert_eq!(fr(6_000_000_000_000, 9_000_000_000_000).to_string(), "2/3");
    }

    #[test_guard::test]
    fn zero_is_stored_as_zero_over_one() {
        assert_eq!(fr(0, 5), fr(0, 1));
        assert_eq!(fr(0, -3), fr(0, 1));
        assert_eq!(fr(0, 5).to_string(), "0");
        assert_eq!(fr(0, -3).to_string(), "0");
    }

    #[test_guard::test]
    fn operations_that_give_zero_are_stored_as_zero_over_one() {
        let zero = fr(0, 1);
        assert_eq!(fr(1, 2) + fr(-1, 2), zero);
        assert_eq!(fr(-1, 3) + fr(1, 3), zero);
        assert_eq!(fr(0, 5) * fr(3, 7), zero);
        assert_eq!(fr(-4, 6) * fr(0, 1), zero);
        assert_eq!(fr(2, 5) * fr(0, -9), zero);
        assert_eq!((fr(1, 2) + fr(-1, 2)).to_string(), "0");
    }

    #[test_guard::test]
    fn display_of_whole_numbers_omits_the_denominator() {
        assert_eq!(fr(4, 2).to_string(), "2");
        assert_eq!(fr(-4, 2).to_string(), "-2");
        assert_eq!(fr(0, 1).to_string(), "0");
        assert_eq!(fr(1, 1).to_string(), "1");
    }

    #[test_guard::test]
    fn display_keeps_the_denominator_of_proper_fractions() {
        assert_eq!(fr(1, 2).to_string(), "1/2");
        assert_eq!(fr(-7, 3).to_string(), "-7/3");
        assert_eq!(fr(22, 7).to_string(), "22/7");
        assert_eq!(fr(-1, 10).to_string(), "-1/10");
    }

    #[test_guard::test]
    fn display_works_inside_format_strings() {
        assert_eq!(format!("x = {}", fr(3, 6)), "x = 1/2");
    }

    #[test_guard::test]
    fn sum_is_reduced_to_lowest_terms() {
        assert_eq!(fr(1, 6) + fr(1, 3), fr(1, 2));
        assert_eq!((fr(1, 6) + fr(1, 3)).to_string(), "1/2");
        assert_eq!((fr(1, 4) + fr(1, 4)).to_string(), "1/2");
        assert_eq!((fr(3, 4) + fr(1, 4)).to_string(), "1");
        assert_eq!((fr(2, 3) + fr(2, 3)).to_string(), "4/3");
    }

    #[test_guard::test]
    fn sum_with_negative_fractions() {
        assert_eq!((fr(-1, 2) + fr(-1, 3)).to_string(), "-5/6");
        assert_eq!((fr(3, 4) + fr(-1, 4)).to_string(), "1/2");
        assert_eq!((fr(1, 3) + fr(-1, 2)).to_string(), "-1/6");
        assert_eq!((fr(1, -2) + fr(1, 3)).to_string(), "-1/6");
    }

    #[test_guard::test]
    fn opposite_fractions_add_up_to_zero() {
        let sum = fr(2, 5) + fr(-2, 5);
        assert_eq!(sum, fr(0, 1));
        assert_eq!(sum.to_string(), "0");
    }

    #[test_guard::test]
    fn adding_zero_changes_nothing() {
        assert_eq!(fr(3, 7) + fr(0, 1), fr(3, 7));
        assert_eq!(fr(0, 1) + fr(-3, 7), fr(-3, 7));
    }

    #[test_guard::test]
    fn addition_is_commutative_and_associative() {
        let (a, b, c) = (fr(1, 2), fr(-2, 3), fr(5, 7));
        assert_eq!(a + b, b + a);
        assert_eq!((a + b) + c, a + (b + c));
    }

    #[test_guard::test]
    fn sum_with_large_denominators() {
        let sum = fr(1, 1_000_000_007) + fr(1, 1_000_000_009);
        assert_eq!(sum.to_string(), "2000000016/1000000016000000063");
    }

    #[test_guard::test]
    fn sum_of_large_whole_numbers() {
        let sum = fr(4_000_000_000_000_000_000, 1) + fr(4_000_000_000_000_000_000, 1);
        assert_eq!(sum.to_string(), "8000000000000000000");
    }

    #[test_guard::test]
    fn product_is_reduced_to_lowest_terms() {
        assert_eq!((fr(4, 9) * fr(3, 2)).to_string(), "2/3");
        assert_eq!((fr(2, 3) * fr(3, 2)).to_string(), "1");
        assert_eq!((fr(5, 6) * fr(6, 5)).to_string(), "1");
        assert_eq!((fr(1, 2) * fr(1, 2)).to_string(), "1/4");
    }

    #[test_guard::test]
    fn product_follows_the_rule_of_signs() {
        assert_eq!((fr(-2, 3) * fr(3, 4)).to_string(), "-1/2");
        assert_eq!((fr(2, 3) * fr(-3, 4)).to_string(), "-1/2");
        assert_eq!((fr(-1, 2) * fr(-1, 2)).to_string(), "1/4");
    }

    #[test_guard::test]
    fn multiplying_by_zero_gives_zero() {
        assert_eq!(fr(3, 7) * fr(0, 1), fr(0, 1));
        assert_eq!((fr(0, 1) * fr(-3, 7)).to_string(), "0");
    }

    #[test_guard::test]
    fn multiplying_by_one_changes_nothing() {
        assert_eq!(fr(-3, 7) * fr(1, 1), fr(-3, 7));
        assert_eq!(fr(1, 1) * fr(-3, 7), fr(-3, 7));
    }

    #[test_guard::test]
    fn multiplication_is_commutative_and_associative() {
        let (a, b, c) = (fr(1, 2), fr(-2, 3), fr(5, 7));
        assert_eq!(a * b, b * a);
        assert_eq!((a * b) * c, a * (b * c));
    }

    #[test_guard::test]
    fn multiplication_distributes_over_addition() {
        let (a, b, c) = (fr(2, 3), fr(-1, 4), fr(5, 6));
        assert_eq!(a * (b + c), a * b + a * c);
    }

    #[test_guard::test]
    fn product_with_large_values() {
        let p = fr(1_000_000_007, 1_000_000_009) * fr(1_000_000_009, 1_000_000_007);
        assert_eq!(p.to_string(), "1");
        let q = fr(3_000_000_000, 1) * fr(3_000_000_000, 1);
        assert_eq!(q.to_string(), "9000000000000000000");
    }

    #[test_guard::test]
    fn operations_agree_with_the_definition_on_small_values() {
        let values: Vec<i64> = (-6..=6).collect();
        for &a in &values {
            for &b in values.iter().filter(|&&b| b != 0) {
                for &c in &values {
                    for &d in values.iter().filter(|&&d| d != 0) {
                        assert_eq!(
                            fr(a, b) + fr(c, d),
                            fr(a * d + c * b, b * d),
                            "{a}/{b} + {c}/{d}"
                        );
                        assert_eq!(fr(a, b) * fr(c, d), fr(a * c, b * d), "{a}/{b} * {c}/{d}");
                    }
                }
            }
        }
    }

    #[test_guard::test]
    fn new_is_reduced_for_all_small_values() {
        for n in -20i64..=20 {
            for d in (-20i64..=20).filter(|&d| d != 0) {
                let text = fr(n, d).to_string();
                let (num, den) = match text.split_once('/') {
                    Some((a, b)) => (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap()),
                    None => (text.parse::<i64>().unwrap(), 1),
                };
                assert!(den >= 1, "new({n}, {d}) printed {text}");
                assert_eq!(num * d, n * den, "new({n}, {d}) printed {text}");
                let (mut a, mut b) = (num.abs(), den);
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                assert_eq!(a, 1, "new({n}, {d}) printed {text} not in lowest terms");
            }
        }
    }
}
