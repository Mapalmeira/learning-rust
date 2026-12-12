/// An arithmetic expression tree. The children are boxed because the enum is recursive.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

/// Exercise 5a. Evaluates `expr`, or returns `None` when it divides by zero anywhere.
///
/// Review of module 3: a recursive `match` on the enum, with `?` on `Option` to give up early.
/// Division truncates towards zero, like `/` on integers.
pub fn eval(expr: &Expr) -> Option<i64> {
    todo!()
}

/// Exercise 5b. Writes `expr` with full parentheses, for example `(1 + (2 * -3))`.
///
/// Numbers are written as they are, `Neg` as `-` followed by its operand, and each operation
/// as `(left op right)` with the operators `+`, `*` and `/`.
pub fn render(expr: &Expr) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(n: i64) -> Box<Expr> {
        Box::new(Expr::Num(n))
    }

    #[test]
    fn evaluate_nested_expression() {
        let expr = Expr::Add(num(1), Box::new(Expr::Mul(num(2), Box::new(Expr::Neg(num(3))))));
        assert_eq!(eval(&expr), Some(-5));
    }

    #[test]
    fn division_truncates() {
        assert_eq!(eval(&Expr::Div(num(7), num(2))), Some(3));
    }

    #[test]
    fn division_by_zero_anywhere_fails() {
        let expr = Expr::Add(num(1), Box::new(Expr::Div(num(1), num(0))));
        assert_eq!(eval(&expr), None);
    }

    #[test]
    fn render_with_parentheses() {
        let expr = Expr::Add(num(1), Box::new(Expr::Mul(num(2), Box::new(Expr::Neg(num(3))))));
        assert_eq!(render(&expr), "(1 + (2 * -3))");
    }
}
