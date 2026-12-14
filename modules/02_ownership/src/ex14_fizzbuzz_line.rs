/// Exercise 14. Returns the FizzBuzz words for 1 to `n`, separated by single spaces.
///
/// For example `fizzbuzz_line(5)` is `"1 2 Fizz 4 Buzz"`, and `fizzbuzz_line(0)` is `""`.
pub fn fizzbuzz_line(n: u32) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fizzbuzz_line(n: u32) -> String {
        test_guard::bounded(move || super::fizzbuzz_line(n))
    }

    #[test]
    fn fizzbuzz_line_up_to_fifteen() {
        assert_eq!(
            fizzbuzz_line(15),
            "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz"
        );
    }

    #[test]
    fn fizzbuzz_line_of_one() {
        assert_eq!(fizzbuzz_line(1), "1");
    }

    #[test]
    fn fizzbuzz_line_of_zero_is_empty() {
        assert_eq!(fizzbuzz_line(0), "");
    }

    #[test]
    fn fizzbuzz_line_of_small_values() {
        let cases = [
            (2, "1 2"),
            (3, "1 2 Fizz"),
            (4, "1 2 Fizz 4"),
            (5, "1 2 Fizz 4 Buzz"),
            (6, "1 2 Fizz 4 Buzz Fizz"),
        ];
        for (n, expected) in cases {
            assert_eq!(fizzbuzz_line(n), expected, "n = {n}");
        }
    }

    #[test]
    fn fizzbuzz_line_ends_with_the_last_word_exactly() {
        for (n, last) in [
            (9, "Fizz"),
            (10, "Buzz"),
            (14, "14"),
            (15, "FizzBuzz"),
            (16, "16"),
        ] {
            let line = fizzbuzz_line(n);
            assert_eq!(line.rsplit(' ').next(), Some(last), "n = {n}");
        }
    }

    #[test]
    fn fizzbuzz_line_has_no_leading_or_trailing_space() {
        for n in [1, 3, 5, 15, 30] {
            let line = fizzbuzz_line(n);
            assert_eq!(line, line.trim(), "n = {n}");
        }
    }

    #[test]
    fn fizzbuzz_line_has_exactly_one_space_between_words() {
        let line = fizzbuzz_line(30);
        assert_eq!(line.matches(' ').count(), 29);
        assert!(!line.contains("  "));
    }

    #[test]
    fn fizzbuzz_line_of_thirty_has_a_second_fizzbuzz() {
        let line = fizzbuzz_line(30);
        assert!(line.ends_with("29 FizzBuzz"));
        assert_eq!(line.matches("FizzBuzz").count(), 2);
    }

    #[test]
    fn fizzbuzz_line_matches_the_rules_for_every_number_up_to_one_hundred() {
        let line = fizzbuzz_line(100);
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(words.len(), 100);
        for (index, word) in words.iter().enumerate() {
            let i = index + 1;
            let expected = if i % 15 == 0 {
                "FizzBuzz".to_string()
            } else if i % 3 == 0 {
                "Fizz".to_string()
            } else if i % 5 == 0 {
                "Buzz".to_string()
            } else {
                i.to_string()
            };
            assert_eq!(*word, expected, "number {i}");
        }
    }
}
