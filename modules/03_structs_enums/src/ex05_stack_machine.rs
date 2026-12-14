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
pub fn run(commands: &[Command]) -> Option<Vec<i32>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn run_pushes_numbers_in_order() {
        let commands = [Command::Push(1), Command::Push(2)];
        assert_eq!(run(&commands), Some(vec![1, 2]));
    }

    #[test_guard::test]
    fn run_add_replaces_two_numbers_by_their_sum() {
        let commands = [Command::Push(1), Command::Push(2), Command::Add];
        assert_eq!(run(&commands), Some(vec![3]));
    }

    #[test_guard::test]
    fn run_pop_removes_the_top_number() {
        let commands = [Command::Push(1), Command::Push(2), Command::Pop];
        assert_eq!(run(&commands), Some(vec![1]));
    }

    #[test_guard::test]
    fn run_pop_on_empty_stack_fails() {
        assert_eq!(run(&[Command::Pop]), None);
    }

    #[test_guard::test]
    fn run_add_with_one_number_fails() {
        assert_eq!(run(&[Command::Push(1), Command::Add]), None);
    }

    #[test_guard::test]
    fn run_without_commands_gives_empty_stack() {
        assert_eq!(run(&[]), Some(vec![]));
    }

    #[test_guard::test]
    fn run_keeps_the_numbers_below_an_add_untouched() {
        let commands = [
            Command::Push(1),
            Command::Push(2),
            Command::Push(3),
            Command::Add,
        ];
        assert_eq!(run(&commands), Some(vec![1, 5]));
    }

    #[test_guard::test]
    fn run_add_can_chain_on_its_own_result() {
        let commands = [
            Command::Push(1),
            Command::Push(2),
            Command::Add,
            Command::Push(3),
            Command::Add,
        ];
        assert_eq!(run(&commands), Some(vec![6]));
    }

    #[test_guard::test]
    fn run_pop_removes_only_the_top_number() {
        let commands = [
            Command::Push(1),
            Command::Push(2),
            Command::Push(3),
            Command::Pop,
        ];
        assert_eq!(run(&commands), Some(vec![1, 2]));
    }

    #[test_guard::test]
    fn run_pop_can_empty_the_stack() {
        let commands = [Command::Push(7), Command::Pop];
        assert_eq!(run(&commands), Some(vec![]));
    }

    #[test_guard::test]
    fn run_fails_when_pop_has_nothing_left_to_remove() {
        let commands = [Command::Push(1), Command::Pop, Command::Pop];
        assert_eq!(run(&commands), None);
    }

    #[test_guard::test]
    fn run_failure_is_not_hidden_by_later_commands() {
        let commands = [Command::Pop, Command::Push(1), Command::Push(2)];
        assert_eq!(run(&commands), None);
        let commands = [
            Command::Add,
            Command::Push(1),
            Command::Push(2),
            Command::Add,
        ];
        assert_eq!(run(&commands), None);
    }

    #[test_guard::test]
    fn run_add_on_an_empty_stack_fails() {
        assert_eq!(run(&[Command::Add]), None);
    }

    #[test_guard::test]
    fn run_add_after_a_pop_leaves_too_few_numbers() {
        let commands = [
            Command::Push(1),
            Command::Push(2),
            Command::Pop,
            Command::Add,
        ];
        assert_eq!(run(&commands), None);
    }

    #[test_guard::test]
    fn run_handles_negative_numbers() {
        let commands = [
            Command::Push(-5),
            Command::Push(2),
            Command::Add,
            Command::Push(-1),
        ];
        assert_eq!(run(&commands), Some(vec![-3, -1]));
    }

    #[test_guard::test]
    fn run_keeps_duplicate_numbers() {
        let commands = [Command::Push(4), Command::Push(4)];
        assert_eq!(run(&commands), Some(vec![4, 4]));
    }
}
