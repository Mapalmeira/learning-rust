/// Exercise 14. Returns the dot product of `a` and `b`, the sum of `a[i] * b[i]`,
/// or `None` when the slices have different lengths. The sum fits in an `i32`.
pub fn dot_product(a: &[i32], b: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn dot_product_of_equal_lengths() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), Some(32));
    }

    #[test_guard::test]
    fn dot_product_of_empty_slices() {
        assert_eq!(dot_product(&[], &[]), Some(0));
    }

    #[test_guard::test]
    fn dot_product_of_different_lengths() {
        assert_eq!(dot_product(&[1, 2], &[1]), None);
    }

    #[test_guard::test]
    fn dot_product_when_the_second_slice_is_longer() {
        assert_eq!(dot_product(&[1], &[1, 2]), None);
    }

    #[test_guard::test]
    fn dot_product_of_an_empty_and_a_non_empty_slice() {
        assert_eq!(
            (dot_product(&[], &[1]), dot_product(&[1], &[])),
            (None, None)
        );
    }

    #[test_guard::test]
    fn dot_product_of_a_longer_slice_with_a_matching_prefix() {
        assert_eq!(dot_product(&[1, 2, 3], &[1, 2]), None);
    }

    #[test_guard::test]
    fn dot_product_of_single_elements() {
        assert_eq!(dot_product(&[6], &[7]), Some(42));
    }

    #[test_guard::test]
    fn dot_product_with_negative_numbers() {
        assert_eq!(dot_product(&[-1, 2], &[3, -4]), Some(-11));
    }

    #[test_guard::test]
    fn dot_product_with_mixed_signs_cancelling_out() {
        assert_eq!(dot_product(&[1, 1], &[5, -5]), Some(0));
    }

    #[test_guard::test]
    fn dot_product_pairs_elements_by_position() {
        assert_eq!(dot_product(&[1, 2, 3], &[3, 2, 1]), Some(10));
    }

    #[test_guard::test]
    fn dot_product_with_a_zero_vector() {
        assert_eq!(dot_product(&[0, 0, 0], &[9, 9, 9]), Some(0));
    }

    #[test_guard::test]
    fn dot_product_with_large_products() {
        assert_eq!(dot_product(&[46_340, 1], &[46_340, 1]), Some(2_147_395_601));
    }
}
