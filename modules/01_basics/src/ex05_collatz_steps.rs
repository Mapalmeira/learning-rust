/// Exercise 5. Counts the steps the Collatz sequence needs to reach 1.
///
/// Each step maps an even `n` to `n / 2` and an odd `n` to `3 * n + 1`.
/// For example `6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1` takes 8 steps.
/// No value of the sequence exceeds `u64::MAX`.
///
/// # Panics
/// Panics when `n` is 0, because the sequence never reaches 1.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collatz_steps(n: u64) -> u32 {
        test_guard::bounded(move || super::collatz_steps(n))
    }

    #[test]
    fn collatz_of_one_takes_no_steps() {
        assert_eq!(collatz_steps(1), 0);
    }

    #[test]
    fn collatz_of_six() {
        assert_eq!(collatz_steps(6), 8);
    }

    #[test]
    fn collatz_of_twenty_seven() {
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    #[should_panic(expected = "n >= 1")]
    fn collatz_rejects_zero() {
        collatz_steps(0);
    }

    #[test]
    fn collatz_of_two_takes_one_step() {
        assert_eq!(collatz_steps(2), 1);
    }

    #[test]
    fn collatz_of_three_goes_up_before_coming_down() {
        assert_eq!(collatz_steps(3), 7);
    }

    #[test]
    fn collatz_of_powers_of_two_halves_each_step() {
        assert_eq!(collatz_steps(1 << 10), 10);
        assert_eq!(collatz_steps(1 << 40), 40);
        assert_eq!(collatz_steps(1 << 62), 62);
    }

    #[test]
    fn collatz_known_long_sequences() {
        assert_eq!(collatz_steps(97), 118);
        assert_eq!(collatz_steps(9663), 184);
        assert_eq!(collatz_steps(837_799), 524);
    }

    #[test]
    fn collatz_values_beyond_the_u32_range() {
        assert_eq!(collatz_steps((1 << 32) + 1), 252);
        assert_eq!(collatz_steps((1 << 40) + 3), 154);
        assert_eq!(collatz_steps(1 << 32), 32);
    }

    #[test]
    fn collatz_steps_of_n_and_twice_n_differ_by_one() {
        test_guard::bounded(|| {
            for n in 1..200u64 {
                assert_eq!(
                    super::collatz_steps(2 * n),
                    super::collatz_steps(n) + 1,
                    "n = {n}"
                );
            }
        });
    }
}
