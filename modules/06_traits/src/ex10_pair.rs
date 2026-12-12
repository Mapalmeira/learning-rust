/// Two values of the same type.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair<T> {
    pub first: T,
    pub second: T,
}

impl<T> Pair<T> {
    /// Exercise 10a. Returns the pair with its two values exchanged. It consumes `self`.
    pub fn swap(self) -> Pair<T> {
        todo!()
    }
}

impl<T: PartialOrd> Pair<T> {
    /// Exercise 10b. Returns a reference to the larger value, or to `first` when they are equal.
    ///
    /// This `impl` block exists only for types that can be compared: `Pair<T>` has `largest`
    /// only when `T: PartialOrd`. Review of module 2: the result borrows from `self`.
    pub fn largest(&self) -> &T {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_exchanges_the_values() {
        let pair = Pair { first: "a".to_string(), second: "b".to_string() };
        assert_eq!(pair.swap(), Pair { first: "b".to_string(), second: "a".to_string() });
    }

    #[test]
    fn largest_of_numbers() {
        assert_eq!(*Pair { first: 3, second: 7 }.largest(), 7);
    }

    #[test]
    fn largest_prefers_first_on_a_tie() {
        let pair = Pair { first: "x".to_string(), second: "x".to_string() };
        assert!(std::ptr::eq(pair.largest(), &pair.first));
    }
}
