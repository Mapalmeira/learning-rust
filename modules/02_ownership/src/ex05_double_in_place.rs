/// Exercise 5. Doubles every number in `numbers`, in place.
///
/// Every doubled number fits in an `i32`.
pub fn double_in_place(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn double_in_place(numbers: &mut [i32]) {
        let mut owned = numbers.to_vec();
        let owned = test_guard::bounded(move || {
            super::double_in_place(&mut owned);
            owned
        });
        numbers.copy_from_slice(&owned);
    }

    #[test]
    fn doubling_changes_an_array() {
        let mut numbers = [1, 2, 3];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [2, 4, 6]);
    }

    #[test]
    fn doubling_changes_only_the_slice() {
        let mut numbers = vec![1, 2, 3, 4];
        double_in_place(&mut numbers[1..3]);
        assert_eq!(numbers, vec![1, 4, 6, 4]);
    }

    #[test]
    fn doubling_an_empty_slice_does_nothing() {
        let mut numbers: [i32; 0] = [];
        double_in_place(&mut numbers);
        assert_eq!(numbers, []);
    }

    #[test]
    fn doubling_one_number() {
        let mut numbers = [21];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [42]);
    }

    #[test]
    fn doubling_zero_and_negative_numbers() {
        let mut numbers = [0, -1, -50];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [0, -2, -100]);
    }

    #[test]
    fn doubling_reaches_the_largest_representable_even_numbers() {
        let mut numbers = [i32::MAX / 2, i32::MIN / 2];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [i32::MAX - 1, i32::MIN]);
    }

    #[test]
    fn doubling_includes_the_first_and_the_last_element() {
        let mut numbers = [1, 1, 1, 1, 1];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [2, 2, 2, 2, 2]);
    }

    #[test]
    fn doubling_a_prefix_leaves_the_rest() {
        let mut numbers = vec![1, 2, 3, 4, 5];
        double_in_place(&mut numbers[..2]);
        assert_eq!(numbers, vec![2, 4, 3, 4, 5]);
    }

    #[test]
    fn doubling_a_suffix_leaves_the_start() {
        let mut numbers = vec![1, 2, 3, 4, 5];
        double_in_place(&mut numbers[3..]);
        assert_eq!(numbers, vec![1, 2, 3, 8, 10]);
    }

    #[test]
    fn doubling_twice_multiplies_by_four() {
        let mut numbers = [3, -3];
        double_in_place(&mut numbers);
        double_in_place(&mut numbers);
        assert_eq!(numbers, [12, -12]);
    }
}
