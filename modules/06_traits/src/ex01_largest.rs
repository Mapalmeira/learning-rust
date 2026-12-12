/// Exercise 1. Returns the largest element of `items`, or `None` when `items` is empty.
///
/// The bounds say what `T` must support: `PartialOrd` for `>` and `Copy` to return an element by value.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_of_integers() {
        assert_eq!(largest(&[3, 9, 4]), Some(9));
    }

    #[test]
    fn largest_of_floats() {
        assert_eq!(largest(&[1.5, -2.0, 0.5]), Some(1.5));
    }

    #[test]
    fn largest_of_chars() {
        assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    }

    #[test]
    fn largest_of_empty_slice() {
        assert_eq!(largest::<i32>(&[]), None);
    }
}
