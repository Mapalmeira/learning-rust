/// Exercise 13. Returns `true` when the decimal digits of `n` read the same in both directions, like `12321`.
///
/// Do not convert the number to text. The result must be correct for every `u64`.
pub fn is_palindrome_number(n: u64) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
