/// Exercise 2. Returns the squares of the even numbers in `numbers`, in their original order.
///
/// Solve it with an iterator chain: `iter`, `filter`, `map` and `collect`.
pub fn squares_of_evens(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_keep_only_even_numbers() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
    }

    #[test]
    fn squares_of_odd_numbers_only() {
        assert_eq!(squares_of_evens(&[1, 3]), Vec::<i32>::new());
    }
}
