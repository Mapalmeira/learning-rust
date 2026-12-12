/// Exercise 17. Replaces every number of `numbers` that is not prime by `0`, in place.
///
/// Review of module 1, exercise 4: write a private helper `fn is_prime(n: u32) -> bool` in this file
/// and call it from a loop over `iter_mut()`. A function without `pub` is visible only inside its module.
pub fn zero_non_primes(numbers: &mut [u32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
