/// Exercise 17. Replaces every number of `numbers` that is not prime by `0`, in place.
pub fn zero_non_primes(numbers: &mut [u32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_non_primes(numbers: &mut [u32]) {
        let mut owned = numbers.to_vec();
        let owned = test_guard::bounded(move || {
            super::zero_non_primes(&mut owned);
            owned
        });
        numbers.copy_from_slice(&owned);
    }

    #[test]
    fn non_primes_become_zero() {
        let mut numbers = [0, 1, 2, 3, 4, 5, 9, 11];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0, 0, 2, 3, 0, 5, 0, 11]);
    }

    #[test]
    fn primes_stay_unchanged() {
        let mut numbers = vec![4_294_967_291, 7];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, vec![4_294_967_291, 7]);
    }

    #[test]
    fn empty_slice_stays_empty() {
        let mut numbers: [u32; 0] = [];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, []);
    }

    #[test]
    fn zero_and_one_are_not_prime() {
        let mut numbers = [0, 1, 1];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0, 0, 0]);
    }

    #[test]
    fn two_is_the_only_even_prime() {
        let mut numbers = [2, 4, 6, 8, 10];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [2, 0, 0, 0, 0]);
    }

    #[test]
    fn squares_of_primes_are_not_prime() {
        let mut numbers = [4, 9, 25, 49, 121, 169, 289];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0; 7]);
    }

    #[test]
    fn products_of_two_different_primes_are_not_prime() {
        let mut numbers = [6, 15, 21, 35, 77, 91];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0; 6]);
    }

    #[test]
    fn repeated_values_are_handled_independently() {
        let mut numbers = [7, 8, 7, 8];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [7, 0, 7, 0]);
    }

    #[test]
    fn the_first_primes_survive() {
        let primes = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];
        let mut numbers = primes;
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, primes);
    }

    #[test]
    fn every_number_below_two_thousand_is_classified_correctly() {
        fn is_prime(n: u32) -> bool {
            n >= 2 && (2..n).all(|d| n % d != 0)
        }
        let mut numbers: Vec<u32> = (0..2000).collect();
        zero_non_primes(&mut numbers);
        for (n, &result) in (0..2000u32).zip(&numbers) {
            let expected = if is_prime(n) { n } else { 0 };
            assert_eq!(result, expected, "input {n}");
        }
    }

    #[test]
    fn primes_around_two_to_the_sixteenth_stay() {
        let mut numbers = [65_521, 65_537];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [65_521, 65_537]);
    }

    #[test]
    fn the_square_of_the_largest_prime_below_two_to_the_sixteenth_is_not_prime() {
        let mut numbers = [4_293_001_441];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0]);
    }

    #[test]
    fn the_largest_primes_of_u32_stay() {
        let mut numbers = [4_294_967_279, 4_294_967_291];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [4_294_967_279, 4_294_967_291]);
    }

    #[test]
    fn the_largest_values_of_u32_that_are_not_prime_become_zero() {
        let mut numbers = [u32::MAX, u32::MAX - 1, u32::MAX - 2];
        zero_non_primes(&mut numbers);
        assert_eq!(numbers, [0, 0, 0]);
    }

    #[test]
    fn zero_non_primes_changes_only_the_slice() {
        let mut numbers = vec![4, 4, 4, 4];
        zero_non_primes(&mut numbers[1..3]);
        assert_eq!(numbers, vec![4, 0, 0, 4]);
    }
}
