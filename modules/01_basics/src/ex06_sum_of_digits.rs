/// Exercise 6. Adds up the decimal digits of `n`, so `1234` gives `10` and `0` gives `0`.
pub fn sum_of_digits(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_of_zero() {
        assert_eq!(sum_of_digits(0), 0);
    }

    #[test]
    fn digits_of_a_single_digit() {
        assert_eq!(sum_of_digits(7), 7);
    }

    #[test]
    fn digits_of_several_digits() {
        assert_eq!(sum_of_digits(1234), 10);
    }

    #[test]
    fn digits_of_the_largest_u64() {
        assert_eq!(sum_of_digits(u64::MAX), 87);
    }
}
