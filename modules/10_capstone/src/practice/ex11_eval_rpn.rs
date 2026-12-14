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
/// Each operator takes the two most recent numbers `a` and `b` (`b` is the latest) and gives `a op b`.
/// Tokens are separated by whitespace. Numbers may be negative, such as `-3`. Division truncates toward zero.
/// Tokens are processed from left to right and the first problem found is the one reported.
/// No operation overflows an `i64`.
pub fn eval_rpn(text: &str) -> Result<i64, RpnError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn simple_expressions() {
        assert_eq!(
            (eval_rpn("3 4 + 2 *"), eval_rpn("10 2 8 * + 3 -")),
            (Ok(14), Ok(23))
        );
    }

    #[test_guard::test]
    fn operand_order_matters() {
        assert_eq!((eval_rpn("10 4 -"), eval_rpn("20 -5 /")), (Ok(6), Ok(-4)));
    }

    #[test_guard::test]
    fn bad_token() {
        assert_eq!(eval_rpn("1 2 x").unwrap_err().to_string(), "bad token 'x'");
    }

    #[test_guard::test]
    fn missing_operand() {
        assert_eq!(eval_rpn("1 +"), Err(RpnError::StackUnderflow));
    }

    #[test_guard::test]
    fn division_by_zero() {
        assert_eq!(eval_rpn("1 0 /"), Err(RpnError::DivideByZero));
    }

    #[test_guard::test]
    fn too_many_or_too_few_results() {
        assert_eq!(
            (eval_rpn("1 2"), eval_rpn("")),
            (Err(RpnError::LeftOver(2)), Err(RpnError::LeftOver(0)))
        );
        assert_eq!(
            RpnError::LeftOver(2).to_string(),
            "expected one result, found 2"
        );
    }

    #[test_guard::test]
    fn a_single_number_is_its_own_result() {
        assert_eq!(eval_rpn("5"), Ok(5));
        assert_eq!(eval_rpn("0"), Ok(0));
    }

    #[test_guard::test]
    fn each_operator_computes_a_op_b() {
        assert_eq!(eval_rpn("7 2 +"), Ok(9));
        assert_eq!(eval_rpn("7 2 -"), Ok(5));
        assert_eq!(eval_rpn("7 2 *"), Ok(14));
        assert_eq!(eval_rpn("7 2 /"), Ok(3));
    }

    #[test_guard::test]
    fn the_second_operand_is_the_latest() {
        assert_eq!(eval_rpn("2 7 -"), Ok(-5));
        assert_eq!(eval_rpn("2 8 /"), Ok(0));
        assert_eq!(eval_rpn("1 2 3 - -"), Ok(2));
    }

    #[test_guard::test]
    fn negative_numbers_are_operands() {
        assert_eq!(eval_rpn("-3"), Ok(-3));
        assert_eq!(eval_rpn("-3 -4 *"), Ok(12));
        assert_eq!(eval_rpn("1 -3 +"), Ok(-2));
        assert_eq!(eval_rpn("-3 -"), Err(RpnError::StackUnderflow));
    }

    #[test_guard::test]
    fn a_lone_minus_is_the_subtraction_operator() {
        assert_eq!(eval_rpn("-"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("3 2 -"), Ok(1));
    }

    #[test_guard::test]
    fn tokens_may_be_separated_by_any_whitespace() {
        assert_eq!(eval_rpn("  3   4\t+\n"), Ok(7));
    }

    #[test_guard::test]
    fn values_beyond_32_bits_are_exact() {
        assert_eq!(eval_rpn("3000000000 3 *"), Ok(9_000_000_000));
    }

    #[test_guard::test]
    fn deeper_expressions() {
        assert_eq!(eval_rpn("5 1 2 + 4 * + 3 -"), Ok(14));
        assert_eq!(eval_rpn("2 3 4 * +"), Ok(14));
    }

    #[test_guard::test]
    fn an_empty_expression_has_no_result() {
        assert_eq!(eval_rpn(""), Err(RpnError::LeftOver(0)));
        assert_eq!(eval_rpn("   \n"), Err(RpnError::LeftOver(0)));
    }

    #[test_guard::test]
    fn leftover_counts_the_numbers_on_the_stack() {
        assert_eq!(eval_rpn("1 2 3"), Err(RpnError::LeftOver(3)));
        assert_eq!(eval_rpn("1 2 + 3"), Err(RpnError::LeftOver(2)));
    }

    #[test_guard::test]
    fn an_operator_without_enough_operands_underflows() {
        assert_eq!(eval_rpn("+"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 +"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 2 + +"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("*"), Err(RpnError::StackUnderflow));
    }

    #[test_guard::test]
    fn division_by_zero_for_any_dividend() {
        assert_eq!(eval_rpn("0 0 /"), Err(RpnError::DivideByZero));
        assert_eq!(eval_rpn("-5 0 /"), Err(RpnError::DivideByZero));
        assert_eq!(eval_rpn("4 2 2 - /"), Err(RpnError::DivideByZero));
    }

    #[test_guard::test]
    fn zero_as_dividend_is_fine() {
        assert_eq!(eval_rpn("0 5 /"), Ok(0));
    }

    #[test_guard::test]
    fn bad_tokens_keep_the_whole_token() {
        assert_eq!(eval_rpn("12a"), Err(RpnError::BadToken("12a".to_string())));
        assert_eq!(eval_rpn("1.5"), Err(RpnError::BadToken("1.5".to_string())));
        assert_eq!(
            eval_rpn("1 2 ++"),
            Err(RpnError::BadToken("++".to_string()))
        );
        assert_eq!(eval_rpn("é"), Err(RpnError::BadToken("é".to_string())));
    }

    #[test_guard::test]
    fn display_of_each_error() {
        assert_eq!(RpnError::StackUnderflow.to_string(), "not enough operands");
        assert_eq!(RpnError::DivideByZero.to_string(), "division by zero");
        assert_eq!(
            RpnError::LeftOver(0).to_string(),
            "expected one result, found 0"
        );
        assert_eq!(
            RpnError::BadToken("é".to_string()).to_string(),
            "bad token 'é'"
        );
    }

    #[test_guard::test]
    fn division_truncates_toward_zero() {
        assert_eq!(eval_rpn("-7 2 /"), Ok(-3));
        assert_eq!(eval_rpn("7 -2 /"), Ok(-3));
        assert_eq!(eval_rpn("-7 -2 /"), Ok(3));
        assert_eq!(eval_rpn("-1 2 /"), Ok(0));
    }

    #[test_guard::test]
    fn the_first_problem_found_from_the_left_is_reported() {
        assert_eq!(eval_rpn("1 0 / x"), Err(RpnError::DivideByZero));
        assert_eq!(eval_rpn("x 1 +"), Err(RpnError::BadToken("x".to_string())));
        assert_eq!(eval_rpn("+ x"), Err(RpnError::StackUnderflow));
        assert_eq!(eval_rpn("1 x +"), Err(RpnError::BadToken("x".to_string())));
        assert_eq!(eval_rpn("1 2 + + x"), Err(RpnError::StackUnderflow));
    }

    #[test_guard::test]
    fn a_problem_is_reported_before_leftover_numbers_are_counted() {
        assert_eq!(eval_rpn("1 2 x"), Err(RpnError::BadToken("x".to_string())));
        assert_eq!(eval_rpn("1 2 3 0 /"), Err(RpnError::DivideByZero));
    }
}
