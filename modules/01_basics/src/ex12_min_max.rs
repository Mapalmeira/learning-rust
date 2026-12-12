/// Exercise 12. Returns the smallest and the largest of three numbers, as a tuple `(min, max)`.
///
/// Practice: returning several values at once with a tuple, like Python and Go do.
/// Solve it with `if` expressions first; then look at the methods `i32::min` and `i32::max`.
pub fn min_max(a: i32, b: i32, c: i32) -> (i32, i32) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_max_in_any_order() {
        assert_eq!(min_max(3, 1, 2), (1, 3));
        assert_eq!(min_max(1, 2, 3), (1, 3));
        assert_eq!(min_max(3, 2, 1), (1, 3));
    }

    #[test]
    fn min_max_with_negatives() {
        assert_eq!(min_max(-5, 0, 5), (-5, 5));
    }

    #[test]
    fn min_max_of_equal_numbers() {
        assert_eq!(min_max(4, 4, 4), (4, 4));
    }
}
