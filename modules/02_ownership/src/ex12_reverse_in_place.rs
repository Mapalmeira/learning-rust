/// Exercise 12. Reverses the order of `numbers`, in place.
///
/// Do not call `reverse`: write the algorithm yourself.
pub fn reverse_in_place(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reverse_in_place(numbers: &mut [i32]) {
        let mut owned = numbers.to_vec();
        let owned = test_guard::bounded(move || {
            super::reverse_in_place(&mut owned);
            owned
        });
        numbers.copy_from_slice(&owned);
    }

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

    #[test]
    fn reverse_one_number() {
        let mut numbers = [7];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [7]);
    }

    #[test]
    fn reverse_two_numbers() {
        let mut numbers = [1, 2];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [2, 1]);
    }

    #[test]
    fn reverse_three_numbers_keeps_the_middle() {
        let mut numbers = [1, 2, 3];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [3, 2, 1]);
    }

    #[test]
    fn reverse_with_duplicates_and_negative_numbers() {
        let mut numbers = [-1, 5, 5, 0, -1];
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [-1, 0, 5, 5, -1]);
    }

    #[test]
    fn reverse_the_middle_of_a_vector() {
        let mut numbers = vec![0, 1, 2, 3, 4, 5];
        reverse_in_place(&mut numbers[1..5]);
        assert_eq!(numbers, vec![0, 4, 3, 2, 1, 5]);
    }

    #[test]
    fn reverse_a_suffix_of_a_vector() {
        let mut numbers = vec![0, 1, 2, 3];
        reverse_in_place(&mut numbers[2..]);
        assert_eq!(numbers, vec![0, 1, 3, 2]);
    }

    #[test]
    fn reverse_twice_restores_the_order() {
        let mut numbers = [4, 8, 15, 16, 23, 42];
        reverse_in_place(&mut numbers);
        reverse_in_place(&mut numbers);
        assert_eq!(numbers, [4, 8, 15, 16, 23, 42]);
    }

    #[test]
    fn reverse_a_long_sequence() {
        let mut numbers: Vec<i32> = (1..=100).collect();
        reverse_in_place(&mut numbers);
        let expected: Vec<i32> = (1..=100).rev().collect();
        assert_eq!(numbers, expected);
    }
}
