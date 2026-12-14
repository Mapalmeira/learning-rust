/// Exercise 2. Returns the FizzBuzz word for `n`.
///
/// Multiples of 15 give `"FizzBuzz"`, multiples of 3 give `"Fizz"`,
/// multiples of 5 give `"Buzz"`, and every other number gives its decimal text.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn fizzbuzz_multiple_of_three() {
        assert_eq!(fizzbuzz(9), "Fizz");
    }

    #[test_guard::test]
    fn fizzbuzz_multiple_of_five() {
        assert_eq!(fizzbuzz(10), "Buzz");
    }

    #[test_guard::test]
    fn fizzbuzz_multiple_of_fifteen() {
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test_guard::test]
    fn fizzbuzz_plain_number() {
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test_guard::test]
    fn fizzbuzz_smallest_numbers_are_plain() {
        assert_eq!(
            (fizzbuzz(1), fizzbuzz(2)),
            ("1".to_string(), "2".to_string())
        );
    }

    #[test_guard::test]
    fn fizzbuzz_first_multiples_of_each_kind() {
        assert_eq!(
            (fizzbuzz(3), fizzbuzz(5), fizzbuzz(15)),
            (
                "Fizz".to_string(),
                "Buzz".to_string(),
                "FizzBuzz".to_string()
            )
        );
    }

    #[test_guard::test]
    fn fizzbuzz_neighbours_of_a_multiple_of_fifteen() {
        assert_eq!(
            (fizzbuzz(14), fizzbuzz(16), fizzbuzz(29), fizzbuzz(31)),
            (
                "14".to_string(),
                "16".to_string(),
                "29".to_string(),
                "31".to_string()
            )
        );
    }

    #[test_guard::test]
    fn fizzbuzz_every_multiple_of_fifteen_up_to_a_thousand() {
        for n in (15..=1000).step_by(15) {
            assert_eq!(fizzbuzz(n), "FizzBuzz", "n = {n}");
        }
    }

    #[test_guard::test]
    fn fizzbuzz_multi_digit_plain_numbers_keep_all_digits() {
        assert_eq!(
            (fizzbuzz(101), fizzbuzz(1234)),
            ("101".to_string(), "1234".to_string())
        );
    }

    #[test_guard::test]
    fn fizzbuzz_large_multiples_of_five_only() {
        assert_eq!(fizzbuzz(1000), "Buzz");
        assert_eq!(fizzbuzz(4_294_967_290), "Buzz");
    }

    #[test_guard::test]
    fn fizzbuzz_large_multiples_of_three_only() {
        assert_eq!(fizzbuzz(999_999), "Fizz");
        assert_eq!(fizzbuzz(4_294_967_292), "Fizz");
    }

    #[test_guard::test]
    fn fizzbuzz_multiple_of_fifteen_beyond_the_u16_range() {
        // 65_550 = 15 * 4370 and 65_550 mod 65_536 = 14.
        assert_eq!(fizzbuzz(65_550), "FizzBuzz");
    }

    #[test_guard::test]
    fn fizzbuzz_largest_u32_values() {
        // u32::MAX = 4294967295 is divisible by 3 and 5.
        assert_eq!(fizzbuzz(u32::MAX), "FizzBuzz");
        assert_eq!(fizzbuzz(u32::MAX - 1), "4294967294");
    }
}
