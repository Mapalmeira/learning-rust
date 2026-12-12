/// Exercise 8. Returns the greatest common divisor of `a` and `b`.
///
/// Use Euclid's algorithm: while `b` is not zero, replace `(a, b)` by `(b, a % b)`; the answer is `a`.
/// A tuple assignment `(a, b) = (b, a % b);` swaps both at once. The parameters must be `mut` for that.
/// By convention `gcd(0, 0)` is `0` and `gcd(n, 0)` is `n`.
pub fn gcd(a: u64, b: u64) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
