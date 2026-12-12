/// Exercise 12. Reverses the order of `numbers`, in place.
///
/// Review of exercise 6: swap the first and the last element, then the second and the second-to-last,
/// and so on until the middle. Write the loop yourself instead of calling `reverse`.
pub fn reverse_in_place(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_an_odd_length_array() {
        let mut numbers = [1, 2, 3, 4, 5];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [5, 4, 3, 2, 1]);
    }

    #[test]
    fn reverse_an_even_length_array() {
        let mut numbers = [1, 2, 3, 4];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [4, 3, 2, 1]);
    }

    #[test]
    fn reverse_only_part_of_a_vector() {
        let mut numbers = vec![1, 2, 3, 4];
        reverse_in_place(&mut numbers[..3]);
        assert_eq!(numbers, vec![3, 2, 1, 4]);
    }

    #[test]
    fn reverse_an_empty_slice() {
        let mut numbers: [i32; 0] = [];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, []);
    }
}
