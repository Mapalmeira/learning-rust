/// Exercise 15. Adds up all natural numbers below `limit` that are multiples of 3 or 5.
///
/// Below 10 these are 3, 5, 6 and 9, which add up to 23. A number such as 15 counts once.
/// Review of exercise 2: the same divisibility tests as FizzBuzz, inside a loop with an accumulator.
pub fn sum_of_multiples(limit: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiples_below_ten() {
        assert_eq!(sum_of_multiples(10), 23);
    }

    #[test]
    fn limit_itself_is_excluded() {
        assert_eq!(sum_of_multiples(6), 8);
    }

    #[test]
    fn nothing_below_three() {
        assert_eq!((sum_of_multiples(0), sum_of_multiples(3)), (0, 0));
    }

    #[test]
    fn multiples_below_one_thousand() {
        assert_eq!(sum_of_multiples(1000), 233_168);
    }
}
