/// Exercise 14. Returns the dot product of `a` and `b`, the sum of `a[i] * b[i]`,
/// or `None` when the slices have different lengths.
pub fn dot_product(a: &[i32], b: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_product_of_equal_lengths() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), Some(32));
    }

    #[test]
    fn dot_product_of_empty_slices() {
        assert_eq!(dot_product(&[], &[]), Some(0));
    }

    #[test]
    fn dot_product_of_different_lengths() {
        assert_eq!(dot_product(&[1, 2], &[1]), None);
    }
}
