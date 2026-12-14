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
    pub fn sum(&self) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_keeps_the_order() {
        let expected = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
        assert_eq!(List::from_slice(&[1, 2]), expected);
    }

    #[test]
    fn length_and_sum() {
        let list = List::from_slice(&[3, 4, 5]);
        assert_eq!((list.len(), list.sum()), (3, 12));
    }

    #[test]
    fn empty_list() {
        let list = List::from_slice(&[]);
        assert_eq!((list.len(), list.sum(), list), (0, 0, List::Nil));
    }
}
