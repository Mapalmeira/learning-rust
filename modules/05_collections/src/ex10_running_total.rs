/// Exercise 10. Returns the running totals of `numbers`: element `i` of the result is the sum of the first `i + 1` numbers.
///
/// `[1, 2, 3]` gives `[1, 3, 6]`. A closure passed to `map` can change a variable it captures
/// mutably (`let mut total = 0;` before the chain). `Iterator::scan` is the alternative made for this.
pub fn running_total(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_total_accumulates() {
        assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    }

    #[test]
    fn running_total_with_negatives() {
        assert_eq!(running_total(&[5, -5, 2]), vec![5, 0, 2]);
    }

    #[test]
    fn running_total_of_nothing() {
        assert_eq!(running_total(&[]), Vec::<i32>::new());
    }
}
