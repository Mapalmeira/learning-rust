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
    pub fn largest(&self) -> &T {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    /// Deliberately neither `Clone` nor `PartialOrd`.
    #[derive(Debug, PartialEq)]
    struct Token(u8);

    #[test_guard::test]
    fn swap_exchanges_the_values() {
        let pair = Pair {
            first: "a".to_string(),
            second: "b".to_string(),
        };
        assert_eq!(
            pair.swap(),
            Pair {
                first: "b".to_string(),
                second: "a".to_string()
            }
        );
    }

    #[test_guard::test]
    fn largest_of_numbers() {
        assert_eq!(
            *Pair {
                first: 3,
                second: 7
            }
            .largest(),
            7
        );
    }

    #[test_guard::test]
    fn largest_prefers_first_on_a_tie() {
        let pair = Pair {
            first: "x".to_string(),
            second: "x".to_string(),
        };
        assert!(std::ptr::eq(pair.largest(), &pair.first));
    }

    #[test_guard::test]
    fn swap_of_integers() {
        assert_eq!(
            Pair {
                first: 1,
                second: 2
            }
            .swap(),
            Pair {
                first: 2,
                second: 1
            }
        );
    }

    #[test_guard::test]
    fn swapping_twice_restores_the_pair() {
        let pair = Pair {
            first: 'a',
            second: 'b',
        };
        assert_eq!(pair.clone().swap().swap(), pair);
    }

    #[test_guard::test]
    fn swap_of_equal_values_changes_nothing() {
        assert_eq!(
            Pair {
                first: 4,
                second: 4
            }
            .swap(),
            Pair {
                first: 4,
                second: 4
            }
        );
    }

    #[test_guard::test]
    fn swap_moves_values_that_cannot_be_cloned() {
        let pair = Pair {
            first: Token(1),
            second: Token(2),
        };
        assert_eq!(
            pair.swap(),
            Pair {
                first: Token(2),
                second: Token(1)
            }
        );
    }

    #[test_guard::test]
    fn swap_moves_the_same_allocations() {
        let a = Rc::new(1);
        let b = Rc::new(2);
        let swapped = Pair {
            first: Rc::clone(&a),
            second: Rc::clone(&b),
        }
        .swap();
        assert!(Rc::ptr_eq(&swapped.first, &b));
        assert!(Rc::ptr_eq(&swapped.second, &a));
        assert_eq!((Rc::strong_count(&a), Rc::strong_count(&b)), (2, 2));
    }

    #[test_guard::test]
    fn largest_when_the_first_is_larger() {
        let pair = Pair {
            first: 9,
            second: 2,
        };
        assert_eq!(*pair.largest(), 9);
        assert!(std::ptr::eq(pair.largest(), &pair.first));
    }

    #[test_guard::test]
    fn largest_returns_a_reference_to_the_second_when_it_is_larger() {
        let pair = Pair {
            first: 2,
            second: 9,
        };
        assert!(std::ptr::eq(pair.largest(), &pair.second));
    }

    #[test_guard::test]
    fn largest_of_negative_numbers() {
        assert_eq!(
            *Pair {
                first: -5,
                second: -2
            }
            .largest(),
            -2
        );
        assert_eq!(
            *Pair {
                first: -2,
                second: -5
            }
            .largest(),
            -2
        );
    }

    #[test_guard::test]
    fn largest_of_floats() {
        assert_eq!(
            *Pair {
                first: 0.5,
                second: 0.25
            }
            .largest(),
            0.5
        );
        assert_eq!(
            *Pair {
                first: -1.5,
                second: 2.5
            }
            .largest(),
            2.5
        );
    }

    #[test_guard::test]
    fn largest_of_chars_and_strings() {
        assert_eq!(
            *Pair {
                first: 'a',
                second: 'b'
            }
            .largest(),
            'b'
        );
        let words = Pair {
            first: "pear".to_string(),
            second: "apple".to_string(),
        };
        assert_eq!(words.largest(), "pear");
    }

    #[test_guard::test]
    fn largest_of_equal_numbers_is_the_first() {
        let pair = Pair {
            first: 5,
            second: 5,
        };
        assert!(std::ptr::eq(pair.largest(), &pair.first));
    }

    #[test_guard::test]
    fn largest_leaves_the_pair_unchanged() {
        let pair = Pair {
            first: 1,
            second: 2,
        };
        pair.largest();
        assert_eq!(
            pair,
            Pair {
                first: 1,
                second: 2
            }
        );
    }
}
