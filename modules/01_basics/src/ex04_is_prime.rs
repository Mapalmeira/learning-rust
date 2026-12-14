/// Exercise 4. Returns `true` when `n` is a prime number.
///
/// `0` and `1` are not prime. The result must be correct for every `u32`, including values close to `u32::MAX`.
pub fn is_prime(n: u32) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_prime(n: u32) -> bool {
        test_guard::bounded(move || super::is_prime(n))
    }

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

    #[test]
    fn prime_matches_a_naive_oracle_below_ten_thousand() {
        test_guard::bounded(|| {
            for n in 0..10_000u32 {
                let expected = n >= 2 && (2..n).all(|d| n % d != 0);
                assert_eq!(super::is_prime(n), expected, "n = {n}");
            }
        });
    }

    #[test]
    fn prime_accepts_three_and_rejects_four() {
        assert!(is_prime(3));
        assert!(!is_prime(4));
    }

    #[test]
    fn prime_rejects_square_of_the_largest_prime_below_two_to_the_sixteen() {
        // 65521 is prime and 65521 * 65521 = 4_293_001_441 fits in a u32.
        assert!(is_prime(65_521));
        assert!(!is_prime(4_293_001_441));
    }

    #[test]
    fn prime_accepts_prime_just_above_two_to_the_sixteen() {
        assert!(is_prime(65_537));
    }

    #[test]
    fn prime_rejects_u32_max_and_its_neighbour() {
        // u32::MAX = 3 * 5 * 17 * 257 * 65537 and 4_294_967_294 is even.
        assert!(!is_prime(u32::MAX));
        assert!(!is_prime(u32::MAX - 1));
    }

    #[test]
    fn prime_rejects_large_composite_with_two_large_factors() {
        // 4_294_967_293 = 9241 * 464_773
        assert!(!is_prime(4_294_967_293));
    }

    #[test]
    fn prime_accepts_a_large_prime_above_two_to_the_thirty_one() {
        assert!(is_prime(2_147_483_659));
    }
}
