/// Exercise 4. Returns the first even number in `numbers`, or `None` when there is none.
pub fn first_even(numbers: &[i32]) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_even_skips_odd_numbers() {
        assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
    }

    #[test]
    fn first_even_without_even_numbers() {
        assert_eq!(first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn first_even_of_empty_slice() {
        assert_eq!(first_even(&[]), None);
    }
}
