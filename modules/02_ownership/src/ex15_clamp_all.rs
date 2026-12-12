/// Exercise 15. Limits every number of `numbers` to the range `low..=high`, in place.
///
/// Numbers below `low` become `low`, numbers above `high` become `high`, and the others stay.
/// Review of exercise 5: change the elements through a `&mut [i32]`. `iter_mut` yields `&mut i32`.
pub fn clamp_all(numbers: &mut [i32], low: i32, high: i32) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
