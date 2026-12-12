/// Exercise 5. Doubles every number in `numbers`, in place.
///
/// A `&mut [i32]` is a mutable slice: it works for arrays and for vectors alike.
pub fn double_in_place(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
