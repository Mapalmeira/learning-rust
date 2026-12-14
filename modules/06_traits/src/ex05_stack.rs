/// Exercise 5. A last-in, first-out stack that works for any element type.
#[derive(Debug)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Creates an empty stack.
    pub fn new() -> Self {
        todo!()
    }

    /// Puts `item` on top of the stack.
    pub fn push(&mut self, item: T) {
        todo!()
    }

    /// Removes and returns the top item, or `None` when the stack is empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Returns a reference to the top item without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the number of items.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` when the stack holds no item.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    /// Deliberately neither `Clone`, `Copy`, `Debug` nor `PartialEq`.
    struct Token(u32);

    #[test_guard::test]
    fn new_stack_is_empty() {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
    }

    #[test_guard::test]
    fn stack_pops_in_reverse_order() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(
            (stack.pop(), stack.pop(), stack.pop()),
            (Some(2), Some(1), None)
        );
    }

    #[test_guard::test]
    fn stack_peek_does_not_remove() {
        let mut stack = Stack::new();
        stack.push("a");
        assert_eq!((stack.peek(), stack.len()), (Some(&"a"), 1));
    }

    #[test_guard::test]
    fn stack_holds_owned_strings() {
        let mut stack = Stack::new();
        stack.push(String::from("hello"));
        assert_eq!(stack.pop(), Some(String::from("hello")));
    }

    #[test_guard::test]
    fn new_stack_has_length_zero_and_nothing_to_peek() {
        let stack: Stack<u8> = Stack::new();
        assert_eq!((stack.len(), stack.peek()), (0, None));
    }

    #[test_guard::test]
    fn pop_on_an_empty_stack_returns_none_and_keeps_it_empty() {
        let mut stack: Stack<i32> = Stack::new();
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.pop(), None);
        assert_eq!((stack.len(), stack.is_empty()), (0, true));
    }

    #[test_guard::test]
    fn peek_shows_the_most_recently_pushed_item() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        stack.push(3);
        assert_eq!(stack.peek(), Some(&3));
    }

    #[test_guard::test]
    fn peek_leaves_the_order_of_the_items_unchanged() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        stack.peek();
        stack.peek();
        assert_eq!(
            (stack.pop(), stack.pop(), stack.pop()),
            (Some(2), Some(1), None)
        );
    }

    #[test_guard::test]
    fn len_follows_pushes_and_pops() {
        let mut stack = Stack::new();
        let mut lengths = vec![stack.len()];
        for n in 0..3 {
            stack.push(n);
            lengths.push(stack.len());
        }
        for _ in 0..3 {
            stack.pop();
            lengths.push(stack.len());
        }
        assert_eq!(lengths, vec![0, 1, 2, 3, 2, 1, 0]);
    }

    #[test_guard::test]
    fn stack_is_not_empty_until_the_last_item_is_popped() {
        let mut stack = Stack::new();
        stack.push('a');
        stack.push('b');
        assert!(!stack.is_empty());
        stack.pop();
        assert!(!stack.is_empty());
        stack.pop();
        assert!(stack.is_empty());
    }

    #[test_guard::test]
    fn pushes_and_pops_can_be_interleaved() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.pop(), Some(2));
        stack.push(3);
        assert_eq!(stack.peek(), Some(&3));
        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
    }

    #[test_guard::test]
    fn stack_can_be_reused_after_it_was_emptied() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.pop();
        stack.push(2);
        assert_eq!((stack.len(), stack.peek()), (1, Some(&2)));
    }

    #[test_guard::test]
    fn stack_keeps_duplicates() {
        let mut stack = Stack::new();
        stack.push(7);
        stack.push(7);
        assert_eq!(
            (stack.len(), stack.pop(), stack.pop(), stack.pop()),
            (2, Some(7), Some(7), None)
        );
    }

    #[test_guard::test]
    fn stack_of_many_items_pops_them_in_reverse() {
        let mut stack = Stack::new();
        for n in 0..1000 {
            stack.push(n);
        }
        assert_eq!(stack.len(), 1000);
        for expected in (0..1000).rev() {
            assert_eq!(stack.pop(), Some(expected));
        }
        assert!(stack.is_empty());
    }

    #[test_guard::test]
    fn stack_holds_values_that_cannot_be_cloned() {
        let mut stack = Stack::new();
        stack.push(Token(1));
        stack.push(Token(2));
        assert_eq!(stack.peek().map(|t| t.0), Some(2));
        assert_eq!(stack.pop().map(|t| t.0), Some(2));
        assert_eq!(stack.pop().map(|t| t.0), Some(1));
    }

    #[test_guard::test]
    fn stack_holds_vectors() {
        let mut stack = Stack::new();
        stack.push(vec![1, 2]);
        stack.push(vec![]);
        assert_eq!(stack.pop(), Some(vec![]));
        assert_eq!(stack.peek(), Some(&vec![1, 2]));
    }

    #[test_guard::test]
    fn peek_returns_a_reference_into_the_stack() {
        let mut stack = Stack::new();
        stack.push(String::from("top"));
        let top: &String = stack.peek().unwrap();
        assert_eq!(top, "top");
        assert_eq!(stack.len(), 1);
    }

    #[test_guard::test]
    fn pop_gives_the_ownership_of_the_item_back() {
        let shared = Rc::new(5);
        let mut stack = Stack::new();
        stack.push(Rc::clone(&shared));
        assert_eq!(Rc::strong_count(&shared), 2);
        let popped = stack.pop().unwrap();
        assert!(stack.is_empty());
        assert_eq!(Rc::strong_count(&shared), 2);
        drop(popped);
        assert_eq!(Rc::strong_count(&shared), 1);
    }

    #[test_guard::test]
    fn items_are_released_when_the_stack_is_dropped() {
        let shared = Rc::new(5);
        let mut stack = Stack::new();
        stack.push(Rc::clone(&shared));
        stack.push(Rc::clone(&shared));
        assert_eq!(Rc::strong_count(&shared), 3);
        drop(stack);
        assert_eq!(Rc::strong_count(&shared), 1);
    }
}
