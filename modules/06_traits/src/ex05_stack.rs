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

    #[test]
    fn new_stack_is_empty() {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
    }

    #[test]
    fn stack_pops_in_reverse_order() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(
            (stack.pop(), stack.pop(), stack.pop()),
            (Some(2), Some(1), None)
        );
    }

    #[test]
    fn stack_peek_does_not_remove() {
        let mut stack = Stack::new();
        stack.push("a");
        assert_eq!((stack.peek(), stack.len()), (Some(&"a"), 1));
    }

    #[test]
    fn stack_holds_owned_strings() {
        let mut stack = Stack::new();
        stack.push(String::from("hello"));
        assert_eq!(stack.pop(), Some(String::from("hello")));
    }
}
