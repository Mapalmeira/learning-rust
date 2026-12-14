/// Exercise 15. Limits every number of `numbers` to the range `low..=high`, in place.
///
/// Numbers below `low` become `low`, numbers above `high` become `high`, and the others stay.
///
/// # Panics
///
/// Panics when `low` is greater than `high`, with a message that contains `low <= high`.
pub fn clamp_all(numbers: &mut [i32], low: i32, high: i32) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clamp_all(numbers: &mut [i32], low: i32, high: i32) {
        let mut owned = numbers.to_vec();
        let owned = test_guard::bounded(move || {
            super::clamp_all(&mut owned, low, high);
            owned
        });
        numbers.copy_from_slice(&owned);
    }

    #[test]
    fn clamp_raises_and_lowers() {
        let mut numbers = [-5, 0, 5, 10, 15];
        clamp_all(&mut numbers, 0, 10);
        assert_eq!(numbers, [0, 0, 5, 10, 10]);
    }

    #[test]
    fn clamp_changes_only_the_slice() {
        let mut numbers = vec![100, 100, 100];
        clamp_all(&mut numbers[1..], 0, 1);
        assert_eq!(numbers, vec![100, 1, 1]);
    }

    #[test]
    fn clamp_of_empty_slice_does_nothing() {
        let mut numbers: [i32; 0] = [];
        clamp_all(&mut numbers, 0, 10);
        assert_eq!(numbers, []);
    }

    #[test]
    fn clamp_keeps_numbers_inside_the_range() {
        let mut numbers = [1, 2, 3, 4];
        clamp_all(&mut numbers, 1, 4);
        assert_eq!(numbers, [1, 2, 3, 4]);
    }

    #[test]
    fn clamp_moves_numbers_just_outside_the_bounds() {
        let mut numbers = [-1, 0, 10, 11];
        clamp_all(&mut numbers, 0, 10);
        assert_eq!(numbers, [0, 0, 10, 10]);
    }

    #[test]
    fn clamp_to_a_single_value() {
        let mut numbers = [-3, 4, 9, 4];
        clamp_all(&mut numbers, 4, 4);
        assert_eq!(numbers, [4, 4, 4, 4]);
    }

    #[test]
    fn clamp_with_a_negative_range() {
        let mut numbers = [-20, -10, -7, -5, 0, 5];
        clamp_all(&mut numbers, -10, -5);
        assert_eq!(numbers, [-10, -10, -7, -5, -5, -5]);
    }

    #[test]
    fn clamp_handles_the_extreme_values_of_the_type() {
        let mut numbers = [i32::MIN, i32::MAX, 0];
        clamp_all(&mut numbers, -10, 10);
        assert_eq!(numbers, [-10, 10, 0]);
    }

    #[test]
    fn clamp_with_the_widest_range_changes_nothing() {
        let mut numbers = [i32::MIN, -1, 0, 1, i32::MAX];
        clamp_all(&mut numbers, i32::MIN, i32::MAX);
        assert_eq!(numbers, [i32::MIN, -1, 0, 1, i32::MAX]);
    }

    #[test]
    fn clamp_changes_the_first_and_the_last_element() {
        let mut numbers = [100, 5, -100];
        clamp_all(&mut numbers, 0, 10);
        assert_eq!(numbers, [10, 5, 0]);
    }

    #[test]
    fn clamp_a_prefix_leaves_the_rest() {
        let mut numbers = vec![50, 50, 50];
        clamp_all(&mut numbers[..2], 0, 9);
        assert_eq!(numbers, vec![9, 9, 50]);
    }

    #[test]
    #[should_panic(expected = "low <= high")]
    fn clamp_panics_when_low_is_greater_than_high() {
        let mut numbers = [1, 2, 3];
        clamp_all(&mut numbers, 10, 0);
    }

    #[test]
    #[should_panic(expected = "low <= high")]
    fn clamp_panics_when_low_is_just_above_high() {
        let mut numbers = [5];
        clamp_all(&mut numbers, 1, 0);
    }

    #[test]
    #[should_panic(expected = "low <= high")]
    fn clamp_panics_on_a_reversed_range_even_for_an_empty_slice() {
        let mut numbers: [i32; 0] = [];
        clamp_all(&mut numbers, 5, -5);
    }

    #[test]
    fn clamp_accepts_equal_bounds_and_gives_that_value_everywhere() {
        let mut numbers = [i32::MIN, -1, 0, 7, 8, i32::MAX];
        clamp_all(&mut numbers, 7, 7);
        assert_eq!(numbers, [7; 6]);
    }
}
