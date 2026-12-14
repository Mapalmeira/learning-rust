/// Exercise 15. Splits `numbers` into consecutive groups of `size` and returns the sum of each group.
///
/// The last group may be shorter. `chunk_sums(&[1, 2, 3, 4, 5], 2)` is `[3, 7, 5]`.
///
/// # Panics
/// Panics when `size` is 0, with a message that contains `size`.
pub fn chunk_sums(numbers: &[i32], size: usize) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn chunks_with_a_shorter_last_group() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
    }

    #[test_guard::test]
    fn one_chunk_holds_everything() {
        assert_eq!(chunk_sums(&[1, 2, 3], 10), vec![6]);
    }

    #[test_guard::test]
    fn chunks_of_nothing() {
        assert_eq!(chunk_sums(&[], 3), Vec::<i32>::new());
    }

    #[test_guard::test]
    #[should_panic(expected = "size")]
    fn chunk_size_zero_panics() {
        chunk_sums(&[1], 0);
    }

    #[test_guard::test]
    #[should_panic(expected = "size")]
    fn chunk_size_zero_panics_even_without_numbers() {
        chunk_sums(&[], 0);
    }

    #[test_guard::test]
    fn chunks_of_size_one_are_the_numbers_themselves() {
        assert_eq!(chunk_sums(&[4, -5, 6], 1), vec![4, -5, 6]);
    }

    #[test_guard::test]
    fn a_size_that_divides_the_length_adds_no_extra_group() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4], 2), vec![3, 7]);
    }

    #[test_guard::test]
    fn a_size_equal_to_the_length_gives_one_group() {
        assert_eq!(chunk_sums(&[1, 2, 3], 3), vec![6]);
    }

    #[test_guard::test]
    fn a_size_one_below_the_length_gives_a_group_and_a_remainder() {
        assert_eq!(chunk_sums(&[1, 2, 3], 2), vec![3, 3]);
    }

    #[test_guard::test]
    fn a_size_one_above_the_length_gives_one_group() {
        assert_eq!(chunk_sums(&[1, 2, 3], 4), vec![6]);
    }

    #[test_guard::test]
    fn the_largest_size_gives_one_group() {
        assert_eq!(chunk_sums(&[1, 2, 3], usize::MAX), vec![6]);
    }

    #[test_guard::test]
    fn a_remainder_of_one_number_is_kept() {
        assert_eq!(chunk_sums(&[1, 1, 1, 1, 1, 1, 1], 3), vec![3, 3, 1]);
    }

    #[test_guard::test]
    fn chunk_sums_with_negative_numbers() {
        assert_eq!(chunk_sums(&[-1, -2, 3, -4], 2), vec![-3, -1]);
    }

    #[test_guard::test]
    fn chunk_sums_of_a_single_number() {
        assert_eq!(chunk_sums(&[8], 5), vec![8]);
    }
}
