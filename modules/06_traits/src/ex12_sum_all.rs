use std::ops::Add;

/// Exercise 12. Adds up the elements of `items` for any type that supports `+`, starting from `T::default()`.
///
/// `Add<Output = T>` says that `T + T` gives a `T`; `Default` provides the starting value (0 for numbers).
/// Review of module 5: `iter().copied().fold(start, |acc, x| acc + x)` does it in one line.
pub fn sum_all<T: Add<Output = T> + Copy + Default>(items: &[T]) -> T {
    todo!()
}

/// A duration in whole minutes. It derives `Default` (zero minutes) and implements `Add`,
/// so it works with `sum_all` without any change to that function.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Minutes(pub u32);

impl Add for Minutes {
    type Output = Minutes;

    fn add(self, other: Minutes) -> Minutes {
        Minutes(self.0 + other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_of_integers() {
        assert_eq!(sum_all(&[1, 2, 3]), 6);
    }

    #[test]
    fn sum_of_floats() {
        assert_eq!(sum_all(&[0.5, 0.25]), 0.75);
    }

    #[test]
    fn sum_of_a_custom_type() {
        assert_eq!(sum_all(&[Minutes(30), Minutes(45)]), Minutes(75));
    }

    #[test]
    fn sum_of_nothing_is_the_default() {
        assert_eq!(sum_all::<Minutes>(&[]), Minutes(0));
    }
}
