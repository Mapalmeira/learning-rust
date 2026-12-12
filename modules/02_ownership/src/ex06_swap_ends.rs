/// Exercise 6. Swaps the first and the last element oxf `numbers`.
///
/// Slices with fewer than two elements stay unchanged.
pub fn swap_ends(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
