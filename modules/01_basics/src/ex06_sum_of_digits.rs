/// Exercise 6. Adds up the decimal digits of `n`, so `1234` gives `10` and `0` gives `0`.
pub fn sum_of_digits(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum_of_digits(n: u64) -> u32 {
        test_guard::bounded(move || super::sum_of_digits(n))
    }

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

    #[test]
    fn digits_of_powers_of_ten_is_one() {
        assert_eq!(sum_of_digits(10), 1);
        assert_eq!(sum_of_digits(1_000_000), 1);
        assert_eq!(sum_of_digits(10_000_000_000_000_000_000), 1);
    }

    #[test]
    fn digits_of_repeated_nines() {
        assert_eq!(sum_of_digits(99), 18);
        assert_eq!(sum_of_digits(9_999_999_999_999_999_999), 171);
    }

    #[test]
    fn digits_with_inner_zeros() {
        assert_eq!(sum_of_digits(1_000_000_007), 8);
        assert_eq!(sum_of_digits(90_509), 23);
    }

    #[test]
    fn digits_beyond_the_u32_range() {
        assert_eq!(
            sum_of_digits(4_294_967_296),
            4 + 2 + 9 + 4 + 9 + 6 + 7 + 2 + 9 + 6
        );
    }

    #[test]
    fn digits_of_every_single_digit_number() {
        test_guard::bounded(|| {
            for d in 0..10u64 {
                assert_eq!(super::sum_of_digits(d), d as u32, "d = {d}");
            }
        });
    }
}
