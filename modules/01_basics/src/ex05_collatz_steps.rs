/// Exercise 5. Counts the steps the Collatz sequence needs to reach 1.
///
/// Each step maps an even `n` to `n / 2` and an odd `n` to `3 * n + 1`.
/// For example `6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1` takes 8 steps.
///
/// # Panics
/// Panics when `n` is 0, because the sequence never reaches 1.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
