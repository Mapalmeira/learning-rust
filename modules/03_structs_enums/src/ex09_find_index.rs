/// Exercise 9. Returns the position of the first element of `numbers` equal to `target`,
/// or `None` when no element is.
pub fn find_index(numbers: &[i32], target: i32) -> Option<usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_index_of_a_present_value() {
        assert_eq!(find_index(&[5, 7, 9], 9), Some(2));
    }

    #[test]
    fn find_index_returns_the_first_match() {
        assert_eq!(find_index(&[1, 2, 1], 1), Some(0));
    }

    #[test]
    fn find_index_of_a_missing_value() {
        assert_eq!(find_index(&[1, 2, 3], 4), None);
    }
}
