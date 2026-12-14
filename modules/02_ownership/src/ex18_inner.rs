/// Exercise 18. Returns `numbers` without its first and its last element.
///
/// `inner(&[1, 2, 3, 4])` is `&[2, 3]`. A slice with fewer than three elements gives an empty slice.
/// The result is a slice of `numbers`: nothing is copied.
pub fn inner(numbers: &[i32]) -> &[i32] {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn inner_drops_both_ends() {
        assert_eq!(inner(&[1, 2, 3, 4]), &[2, 3]);
    }

    #[test_guard::test]
    fn inner_of_three_numbers() {
        assert_eq!(inner(&[1, 2, 3]), &[2]);
    }

    #[test_guard::test]
    fn inner_of_short_slices_is_empty() {
        assert!(inner(&[1, 2]).is_empty() && inner(&[]).is_empty());
    }

    #[test_guard::test]
    fn inner_points_into_the_input() {
        let numbers = vec![1, 2, 3];
        assert!(std::ptr::eq(inner(&numbers), &numbers[1..2]));
    }

    #[test_guard::test]
    fn inner_of_empty_slice_is_empty() {
        assert_eq!(inner(&[]), &[] as &[i32]);
    }

    #[test_guard::test]
    fn inner_of_one_number_is_empty() {
        assert_eq!(inner(&[5]), &[] as &[i32]);
    }

    #[test_guard::test]
    fn inner_of_two_numbers_is_empty() {
        assert_eq!(inner(&[5, 6]), &[] as &[i32]);
    }

    #[test_guard::test]
    fn inner_of_five_numbers() {
        assert_eq!(inner(&[1, 2, 3, 4, 5]), &[2, 3, 4]);
    }

    #[test_guard::test]
    fn inner_of_every_length_up_to_eight() {
        for len in 0..=8i32 {
            let numbers: Vec<i32> = (0..len).collect();
            let expected: Vec<i32> = if len < 3 {
                vec![]
            } else {
                (1..len - 1).collect()
            };
            assert_eq!(inner(&numbers), expected.as_slice(), "length {len}");
        }
    }

    #[test_guard::test]
    fn inner_keeps_equal_ends_and_middle_values() {
        assert_eq!(inner(&[7, 7, 7, 7]), &[7, 7]);
    }

    #[test_guard::test]
    fn inner_works_with_negative_and_extreme_numbers() {
        assert_eq!(inner(&[i32::MAX, -1, i32::MIN, 0]), &[-1, i32::MIN]);
    }

    #[test_guard::test]
    fn inner_points_into_the_input_for_a_longer_slice() {
        let numbers = vec![7, 7, 7, 7, 7];
        assert!(std::ptr::eq(inner(&numbers), &numbers[1..4]));
    }

    #[test_guard::test]
    fn inner_of_a_part_of_a_vector_is_inside_that_part() {
        let numbers = vec![0, 1, 2, 3, 4, 5];
        assert!(std::ptr::eq(inner(&numbers[1..5]), &numbers[2..4]));
    }
}
