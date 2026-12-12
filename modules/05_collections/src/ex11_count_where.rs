/// Exercise 11. Counts the numbers of `numbers` for which `predicate` returns `true`.
///
/// Review of exercise 6: a function that takes a closure as a parameter. `filter` then `count`.
pub fn count_where(numbers: &[i32], predicate: impl Fn(i32) -> bool) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_even_numbers() {
        assert_eq!(count_where(&[1, 2, 3, 4], |n| n % 2 == 0), 2);
    }

    #[test]
    fn count_with_a_captured_threshold() {
        let threshold = 10;
        assert_eq!(count_where(&[5, 10, 15, 20], |n| n > threshold), 2);
    }

    #[test]
    fn count_in_empty_slice() {
        assert_eq!(count_where(&[], |_| true), 0);
    }
}
