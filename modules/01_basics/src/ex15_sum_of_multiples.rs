/// Exercise 15. Adds up all natural numbers below `limit` that are multiples of 3 or 5.
///
/// Below 10 these are 3, 5, 6 and 9, which add up to 23. A number such as 15 counts once.
pub fn sum_of_multiples(limit: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum_of_multiples(limit: u32) -> u64 {
        test_guard::bounded(move || super::sum_of_multiples(limit))
    }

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

    #[test]
    fn multiples_matches_a_naive_oracle_below_two_hundred() {
        test_guard::bounded(|| {
            for limit in 0..200u32 {
                let expected: u64 = (0..limit)
                    .filter(|n| n % 3 == 0 || n % 5 == 0)
                    .map(u64::from)
                    .sum();
                assert_eq!(super::sum_of_multiples(limit), expected, "limit = {limit}");
            }
        });
    }

    #[test]
    fn multiples_limit_one_and_two_have_none() {
        assert_eq!((sum_of_multiples(1), sum_of_multiples(2)), (0, 0));
    }

    #[test]
    fn multiples_first_multiple_of_each_kind_appears_just_after_its_limit() {
        assert_eq!(sum_of_multiples(4), 3);
        assert_eq!(sum_of_multiples(5), 3);
        assert_eq!(sum_of_multiples(6), 8);
    }

    #[test]
    fn multiples_fifteen_is_counted_once() {
        assert_eq!(sum_of_multiples(15), 45);
        assert_eq!(sum_of_multiples(16), 60);
    }

    #[test]
    fn multiples_sum_does_not_fit_in_a_u32() {
        assert_eq!(sum_of_multiples(1_000_000), 233_333_166_668);
    }

    #[test]
    fn multiples_below_ten_million() {
        assert_eq!(sum_of_multiples(10_000_000), 23_333_331_666_668);
    }
}
