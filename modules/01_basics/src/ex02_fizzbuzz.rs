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

    #[test]
    fn fizzbuzz_multiple_of_three() {
        assert_eq!(fizzbuzz(9), "Fizz");
    }

    #[test]
    fn fizzbuzz_multiple_of_five() {
        assert_eq!(fizzbuzz(10), "Buzz");
    }

    #[test]
    fn fizzbuzz_multiple_of_fifteen() {
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test]
    fn fizzbuzz_plain_number() {
        assert_eq!(fizzbuzz(7), "7");
    }
}
