/// Exercise 14. Returns the FizzBuzz words for 1 to `n`, separated by single spaces.
///
/// For example `fizzbuzz_line(5)` is `"1 2 Fizz 4 Buzz"`, and `fizzbuzz_line(0)` is `""`.
/// Review of module 1: the FizzBuzz rules, plus building an owned `String` piece by piece.
/// `push_str` appends a `&str`; pass `&word` to it when `word` is a `String`.
pub fn fizzbuzz_line(n: u32) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
