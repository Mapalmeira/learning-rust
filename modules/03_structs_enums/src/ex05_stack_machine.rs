/// An instruction for a tiny stack machine.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Puts a number on top of the stack.
    Push(i32),
    /// Removes the number on top of the stack.
    Pop,
    /// Removes the two numbers on top of the stack and pushes their sum.
    Add,
}

/// Exercise 5. Runs `commands` in order, starting from an empty stack, and returns the final stack.
///
/// The bottom of the stack is the first element of the returned vector.
/// Returns `None` as soon as a command needs more numbers than the stack holds.
/// The `?` operator on an `Option` returns `None` from the function early.
pub fn run(commands: &[Command]) -> Option<Vec<i32>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_pushes_numbers_in_order() {
        let commands = [Command::Push(1), Command::Push(2)];
        assert_eq!(run(&commands), Some(vec![1, 2]));
    }

    #[test]
    fn run_add_replaces_two_numbers_by_their_sum() {
        let commands = [Command::Push(1), Command::Push(2), Command::Add];
        assert_eq!(run(&commands), Some(vec![3]));
    }

    #[test]
    fn run_pop_removes_the_top_number() {
        let commands = [Command::Push(1), Command::Push(2), Command::Pop];
        assert_eq!(run(&commands), Some(vec![1]));
    }

    #[test]
    fn run_pop_on_empty_stack_fails() {
        assert_eq!(run(&[Command::Pop]), None);
    }

    #[test]
    fn run_add_with_one_number_fails() {
        assert_eq!(run(&[Command::Push(1), Command::Add]), None);
    }

    #[test]
    fn run_without_commands_gives_empty_stack() {
        assert_eq!(run(&[]), Some(vec![]));
    }
}
