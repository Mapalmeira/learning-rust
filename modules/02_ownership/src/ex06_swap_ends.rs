/// Exercise 6. Swaps the first and the last element of `numbers`.
///
/// Slices with fewer than two elements stay unchanged.
pub fn swap_ends(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swap_ends(numbers: &mut [i32]) {
        let mut owned = numbers.to_vec();
        let owned = test_guard::bounded(move || {
            super::swap_ends(&mut owned);
            owned
        });
        numbers.copy_from_slice(&owned);
    }

    #[test]
    fn swap_ends_of_three_numbers() {
        let mut numbers = [1, 2, 3];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [3, 2, 1]);
    }

    #[test]
    fn swap_ends_of_one_number_does_nothing() {
        let mut numbers = [7];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [7]);
    }

    #[test]
    fn swap_ends_of_empty_slice_does_nothing() {
        let mut numbers: [i32; 0] = [];
        swap_ends(&mut numbers);
        assert_eq!(numbers, []);
    }

    #[test]
    fn swap_ends_of_two_numbers() {
        let mut numbers = [1, 2];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [2, 1]);
    }

    #[test]
    fn swap_ends_leaves_the_middle_in_place() {
        let mut numbers = [1, 2, 3, 4];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [4, 2, 3, 1]);
    }

    #[test]
    fn swap_ends_of_five_numbers() {
        let mut numbers = [1, 2, 3, 4, 5];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [5, 2, 3, 4, 1]);
    }

    #[test]
    fn swap_ends_of_equal_ends_changes_nothing() {
        let mut numbers = [9, 1, 2, 9];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [9, 1, 2, 9]);
    }

    #[test]
    fn swap_ends_with_extreme_and_negative_values() {
        let mut numbers = [i32::MIN, 0, -1, i32::MAX];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [i32::MAX, 0, -1, i32::MIN]);
    }

    #[test]
    fn swap_ends_changes_only_the_slice() {
        let mut numbers = vec![0, 1, 2, 3, 4];
        swap_ends(&mut numbers[1..4]);
        assert_eq!(numbers, vec![0, 3, 2, 1, 4]);
    }

    #[test]
    fn swap_ends_twice_restores_the_slice() {
        let mut numbers = [1, 2, 3, 4];
        swap_ends(&mut numbers);
        swap_ends(&mut numbers);
        assert_eq!(numbers, [1, 2, 3, 4]);
    }
}
