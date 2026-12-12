use std::collections::HashMap;
use std::hash::Hash;

/// Exercise 15. Counts how often each distinct element occurs in `items`.
///
/// Review of module 5, exercise 1, for any element type. To be a `HashMap` key, `T` must be
/// `Eq + Hash`; `Clone` is needed because the map owns its keys while `items` is only borrowed.
pub fn frequencies<T: Eq + Hash + Clone>(items: &[T]) -> HashMap<T, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequencies_of_characters() {
        let counts = frequencies(&['a', 'b', 'a']);
        assert_eq!((counts[&'a'], counts[&'b'], counts.len()), (2, 1, 2));
    }

    #[test]
    fn frequencies_of_strings() {
        let words = ["x".to_string(), "y".to_string(), "x".to_string()];
        assert_eq!(frequencies(&words)["x"], 2);
    }

    #[test]
    fn frequencies_of_nothing() {
        assert!(frequencies::<i32>(&[]).is_empty());
    }
}
