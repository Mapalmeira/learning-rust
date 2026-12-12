/// Exercise 18. Returns `numbers` without its first and its last element.
///
/// `inner(&[1, 2, 3, 4])` is `&[2, 3]`. A slice with fewer than three elements gives an empty slice.
/// Review of exercise 2: the result is a slice into the caller's data, made with a range such as `&numbers[1..n]`.
pub fn inner(numbers: &[i32]) -> &[i32] {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inner_drops_both_ends() {
        assert_eq!(inner(&[1, 2, 3, 4]), &[2, 3]);
    }

    #[test]
    fn inner_of_three_numbers() {
        assert_eq!(inner(&[1, 2, 3]), &[2]);
    }

    #[test]
    fn inner_of_short_slices_is_empty() {
        assert!(inner(&[1, 2]).is_empty() && inner(&[]).is_empty());
    }

    #[test]
    fn inner_points_into_the_input() {
        let numbers = vec![1, 2, 3];
        assert!(std::ptr::eq(inner(&numbers), &numbers[1..2]));
    }
}
