/// A linked list in its simplest form: each `Cons` cell holds a value and the rest of the list.
#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    /// Exercise 4a. Builds a list holding `values` in the same order.
    pub fn from_slice(values: &[i32]) -> List {
        todo!()
    }

    /// Exercise 4b. Returns the number of values. Write it with recursion.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Exercise 4c. Returns the sum of the values, with a loop this time instead of recursion.
    /// The sum fits in an `i32`.
    pub fn sum(&self) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_keeps_the_order() {
        test_guard::bounded(|| {
            let expected = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
            assert_eq!(List::from_slice(&[1, 2]), expected);
        });
    }

    #[test]
    fn length_and_sum() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[3, 4, 5]);
            assert_eq!((list.len(), list.sum()), (3, 12));
        });
    }

    #[test]
    fn empty_list() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[]);
            assert_eq!((list.len(), list.sum(), list), (0, 0, List::Nil));
        });
    }

    #[test]
    fn single_value_list() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[7]);
            assert_eq!(list, List::Cons(7, Box::new(List::Nil)));
            assert_eq!((list.len(), list.sum()), (1, 7));
        });
    }

    #[test]
    fn three_values_keep_the_order() {
        test_guard::bounded(|| {
            let expected = List::Cons(
                1,
                Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
            );
            assert_eq!(List::from_slice(&[1, 2, 3]), expected);
        });
    }

    #[test]
    fn descending_values_are_not_sorted() {
        test_guard::bounded(|| {
            let expected = List::Cons(
                3,
                Box::new(List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))))),
            );
            assert_eq!(List::from_slice(&[3, 1, 2]), expected);
        });
    }

    #[test]
    fn duplicates_are_kept() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[4, 4, 4]);
            assert_eq!((list.len(), list.sum()), (3, 12));
        });
    }

    #[test]
    fn negative_values_are_summed_with_their_sign() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[-1, -2, 5, -10]);
            assert_eq!((list.len(), list.sum()), (4, -8));
        });
    }

    #[test]
    fn zeros_count_in_the_length() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[0, 0, 0, 0]);
            assert_eq!((list.len(), list.sum()), (4, 0));
        });
    }

    #[test]
    fn sum_handles_i32_extremes() {
        test_guard::bounded(|| {
            assert_eq!(List::from_slice(&[i32::MAX]).sum(), i32::MAX);
            assert_eq!(List::from_slice(&[i32::MIN]).sum(), i32::MIN);
            assert_eq!(List::from_slice(&[i32::MAX, i32::MIN]).sum(), -1);
            assert_eq!(List::from_slice(&[i32::MAX, 0, -1]).sum(), i32::MAX - 1);
        });
    }

    #[test]
    fn long_list_has_the_right_length_and_sum() {
        test_guard::bounded(|| {
            let values: Vec<i32> = (1..=1000).collect();
            let list = List::from_slice(&values);
            assert_eq!((list.len(), list.sum()), (1000, 500_500));
        });
    }

    #[test]
    fn tail_of_the_list_is_the_rest_of_the_values() {
        test_guard::bounded(|| {
            let list = List::from_slice(&[9, 8, 7]);
            let List::Cons(head, tail) = list else {
                panic!("list should not be empty")
            };
            assert_eq!(head, 9);
            assert_eq!(*tail, List::from_slice(&[8, 7]));
        });
    }

    #[test]
    fn nil_is_empty() {
        test_guard::bounded(|| {
            assert_eq!((List::Nil.len(), List::Nil.sum()), (0, 0));
        });
    }
}
