/// Exercise 14. Returns the element of `numbers` at `index`, or an error message when the index is too large.
///
/// The message is `index <i> out of range for length <n>`.
pub fn get_at(numbers: &[i32], index: usize) -> Result<i32, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn element_inside_the_slice() {
        assert_eq!(get_at(&[10, 20, 30], 1), Ok(20));
    }

    #[test_guard::test]
    fn index_past_the_end() {
        assert_eq!(
            get_at(&[10, 20, 30], 3),
            Err("index 3 out of range for length 3".to_string())
        );
    }

    #[test_guard::test]
    fn empty_slice_has_no_element() {
        assert!(get_at(&[], 0).is_err());
    }

    #[test_guard::test]
    fn first_and_last_elements() {
        let numbers = [10, 20, 30];
        assert_eq!((get_at(&numbers, 0), get_at(&numbers, 2)), (Ok(10), Ok(30)));
    }

    #[test_guard::test]
    fn single_element_slice() {
        assert_eq!(get_at(&[-5], 0), Ok(-5));
        assert_eq!(
            get_at(&[-5], 1),
            Err("index 1 out of range for length 1".to_string())
        );
    }

    #[test_guard::test]
    fn elements_keep_their_sign_and_extreme_values() {
        let numbers = [i32::MIN, 0, i32::MAX];
        assert_eq!(get_at(&numbers, 0), Ok(i32::MIN));
        assert_eq!(get_at(&numbers, 2), Ok(i32::MAX));
    }

    #[test_guard::test]
    fn message_of_an_empty_slice() {
        assert_eq!(
            get_at(&[], 0),
            Err("index 0 out of range for length 0".to_string())
        );
    }

    #[test_guard::test]
    fn message_names_the_index_and_the_length_in_that_order() {
        assert_eq!(
            get_at(&[1, 2], 7),
            Err("index 7 out of range for length 2".to_string())
        );
    }

    #[test_guard::test]
    fn message_for_the_largest_index() {
        assert_eq!(
            get_at(&[1, 2, 3], usize::MAX),
            Err("index 18446744073709551615 out of range for length 3".to_string())
        );
    }
}
