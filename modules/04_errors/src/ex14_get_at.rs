/// Exercise 14. Returns the element of `numbers` at `index`, or an error message when the index is too large.
///
/// The message is `index <i> out of range for length <n>`.
/// `slice.get(index)` returns an `Option<&i32>`. `Option::ok_or_else` turns `None` into an error,
/// building the message only when it is needed, and `copied` turns `&i32` into `i32`.
pub fn get_at(numbers: &[i32], index: usize) -> Result<i32, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_inside_the_slice() {
        assert_eq!(get_at(&[10, 20, 30], 1), Ok(20));
    }

    #[test]
    fn index_past_the_end() {
        assert_eq!(
            get_at(&[10, 20, 30], 3),
            Err("index 3 out of range for length 3".to_string())
        );
    }

    #[test]
    fn empty_slice_has_no_element() {
        assert!(get_at(&[], 0).is_err());
    }
}
