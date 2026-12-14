/// Exercise 6. Counts how many elements of `items` are equal to `target`.
pub fn count_matching<T: PartialEq>(items: &[T], target: &T) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matching_integers() {
        assert_eq!(count_matching(&[1, 2, 1, 1], &1), 3);
    }

    #[test]
    fn count_matching_strings() {
        let words = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        assert_eq!(count_matching(&words, &"a".to_string()), 2);
    }

    #[test]
    fn count_matching_in_empty_slice() {
        assert_eq!(count_matching::<char>(&[], &'x'), 0);
    }
}
