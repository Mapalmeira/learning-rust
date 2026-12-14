/// Exercise 4. Returns `true` when `n` is a prime number.
///
/// `0` and `1` are not prime. The result must be correct for every `u32`, including values close to `u32::MAX`.
pub fn is_prime(n: u32) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prime_rejects_zero_and_one() {
        assert!(!is_prime(0) && !is_prime(1));
    }

    #[test]
    fn prime_accepts_two() {
        assert!(is_prime(2));
    }

    #[test]
    fn prime_rejects_composite() {
        assert!(!is_prime(91));
    }

    #[test]
    fn prime_rejects_square_of_a_prime() {
        assert!(!is_prime(9) && !is_prime(49));
    }

    #[test]
    fn prime_accepts_largest_u32_prime() {
        assert!(is_prime(4_294_967_291));
    }
}
