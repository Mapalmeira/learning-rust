use std::fmt;

/// Why a reverse Polish expression cannot be evaluated.
#[derive(Debug, PartialEq)]
pub enum RpnError {
    /// A token is neither a number nor `+ - * /`. It holds the token.
    BadToken(String),
    /// An operator found fewer than two numbers on the stack.
    StackUnderflow,
    /// Division by zero.
    DivideByZero,
    /// The expression did not end with exactly one number on the stack. It holds how many there were.
    LeftOver(usize),
}

/// Exercise 11a. Prints `bad token '<t>'`, `not enough operands`, `division by zero` or `expected one result, found <n>`.
impl fmt::Display for RpnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 11b. Evaluates an expression in reverse Polish notation, such as `"3 4 + 2 *"` (which is 14).
///
/// Review of module 3, exercise 5 (the stack machine) with the errors of module 4: numbers are pushed,
/// and each operator pops two numbers `a` and `b` (`b` was on top) and pushes `a op b`.
/// Tokens are separated by whitespace. Numbers may be negative, such as `-3`.
pub fn eval_rpn(text: &str) -> Result<i64, RpnError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_expressions() {
        assert_eq!((eval_rpn("3 4 + 2 *"), eval_rpn("10 2 8 * + 3 -")), (Ok(14), Ok(23)));
    }

    #[test]
    fn operand_order_matters() {
        assert_eq!((eval_rpn("10 4 -"), eval_rpn("20 -5 /")), (Ok(6), Ok(-4)));
    }

    #[test]
    fn bad_token() {
        assert_eq!(eval_rpn("1 2 x").unwrap_err().to_string(), "bad token 'x'");
    }

    #[test]
    fn missing_operand() {
        assert_eq!(eval_rpn("1 +"), Err(RpnError::StackUnderflow));
    }

    #[test]
    fn division_by_zero() {
        assert_eq!(eval_rpn("1 0 /"), Err(RpnError::DivideByZero));
    }

    #[test]
    fn too_many_or_too_few_results() {
        assert_eq!(
            (eval_rpn("1 2"), eval_rpn("")),
            (Err(RpnError::LeftOver(2)), Err(RpnError::LeftOver(0)))
        );
        assert_eq!(RpnError::LeftOver(2).to_string(), "expected one result, found 2");
    }
}
