/// Exercise 13. Returns `true` when the decimal digits of `n` read the same in both directions, like `12321`.
///
/// Do not convert the number to text. The result must be correct for every `u64`.
pub fn is_palindrome_number(n: u64) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_palindrome_number(n: u64) -> bool {
        test_guard::bounded(move || super::is_palindrome_number(n))
    }

    #[test]
    fn single_digits_are_palindromes() {
        assert!(is_palindrome_number(0) && is_palindrome_number(7));
    }

    #[test]
    fn odd_and_even_length_palindromes() {
        assert!(is_palindrome_number(12321) && is_palindrome_number(1221));
    }

    #[test]
    fn trailing_zero_is_not_a_palindrome() {
        assert!(!is_palindrome_number(10));
    }

    #[test]
    fn largest_u64_is_not_a_palindrome() {
        assert!(!is_palindrome_number(u64::MAX));
    }

    #[test]
    fn palindrome_matches_a_text_based_oracle_below_twenty_thousand() {
        test_guard::bounded(|| {
            for n in 0..20_000u64 {
                let s = n.to_string();
                let expected = s.chars().eq(s.chars().rev());
                assert_eq!(super::is_palindrome_number(n), expected, "n = {n}");
            }
        });
    }

    #[test]
    fn palindrome_every_single_digit() {
        test_guard::bounded(|| {
            for n in 0..10 {
                assert!(super::is_palindrome_number(n), "n = {n}");
            }
        });
    }

    #[test]
    fn palindrome_repeated_digits() {
        assert!(is_palindrome_number(11) && is_palindrome_number(999_999));
    }

    #[test]
    fn palindrome_with_inner_zeros() {
        assert!(is_palindrome_number(1001) && is_palindrome_number(10_301));
        assert!(!is_palindrome_number(1002));
    }

    #[test]
    fn palindrome_multiples_of_ten_are_not_palindromes() {
        assert!(!is_palindrome_number(100) && !is_palindrome_number(1_000_000));
    }

    #[test]
    fn palindrome_with_nineteen_digits() {
        assert!(is_palindrome_number(1_000_000_000_000_000_001));
        assert!(!is_palindrome_number(1_000_000_000_000_000_011));
    }

    #[test]
    fn palindrome_with_twenty_digits() {
        assert!(is_palindrome_number(12_345_678_900_987_654_321));
        assert!(is_palindrome_number(10_000_000_000_000_000_001));
    }

    #[test]
    fn palindrome_whose_reversal_does_not_fit_in_a_u64() {
        // The digits of 10_000_000_000_000_000_009 reversed form 90_000_000_000_000_000_001 > u64::MAX.
        assert!(!is_palindrome_number(10_000_000_000_000_000_009));
        assert!(!is_palindrome_number(u64::MAX - 1));
    }
}
