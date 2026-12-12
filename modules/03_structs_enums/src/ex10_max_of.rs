/// Exercise 10. Returns the largest number of `numbers`, or `None` when the slice is empty.
///
/// Review of module 1, exercise 12, for any number of values. Start from `None` and replace it
/// while you loop. A `match` on `(current, number)` or `Option::map_or` keep it short.
pub fn max_of(numbers: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_of_mixed_numbers() {
        assert_eq!(max_of(&[3, -1, 8, 2]), Some(8));
    }

    #[test]
    fn max_of_negative_numbers() {
        assert_eq!(max_of(&[-3, -1, -8]), Some(-1));
    }

    #[test]
    fn max_of_empty_slice() {
        assert_eq!(max_of(&[]), None);
    }
}
