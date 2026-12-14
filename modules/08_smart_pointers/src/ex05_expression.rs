/// An arithmetic expression tree.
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
/// Division truncates towards zero, like `/` on integers.
/// No operation overflows an `i64`.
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

    #[test_guard::test]
    fn evaluate_nested_expression() {
        let expr = Expr::Add(
            num(1),
            Box::new(Expr::Mul(num(2), Box::new(Expr::Neg(num(3))))),
        );
        assert_eq!(eval(&expr), Some(-5));
    }

    #[test_guard::test]
    fn division_truncates() {
        assert_eq!(eval(&Expr::Div(num(7), num(2))), Some(3));
    }

    #[test_guard::test]
    fn division_by_zero_anywhere_fails() {
        let expr = Expr::Add(num(1), Box::new(Expr::Div(num(1), num(0))));
        assert_eq!(eval(&expr), None);
    }

    #[test_guard::test]
    fn render_with_parentheses() {
        let expr = Expr::Add(
            num(1),
            Box::new(Expr::Mul(num(2), Box::new(Expr::Neg(num(3))))),
        );
        assert_eq!(render(&expr), "(1 + (2 * -3))");
    }

    fn neg(e: Box<Expr>) -> Box<Expr> {
        Box::new(Expr::Neg(e))
    }

    #[test_guard::test]
    fn a_number_evaluates_to_itself() {
        for n in [0, 1, -1, i64::MAX, i64::MIN] {
            assert_eq!(eval(&Expr::Num(n)), Some(n), "Num({n})");
        }
    }

    #[test_guard::test]
    fn negation_changes_the_sign() {
        assert_eq!(eval(&Expr::Neg(num(5))), Some(-5));
        assert_eq!(eval(&Expr::Neg(num(-5))), Some(5));
        assert_eq!(eval(&Expr::Neg(num(0))), Some(0));
        assert_eq!(eval(&Expr::Neg(neg(num(8)))), Some(8));
    }

    #[test_guard::test]
    fn addition_and_multiplication() {
        assert_eq!(eval(&Expr::Add(num(2), num(3))), Some(5));
        assert_eq!(eval(&Expr::Add(num(-2), num(-3))), Some(-5));
        assert_eq!(eval(&Expr::Mul(num(4), num(-3))), Some(-12));
        assert_eq!(eval(&Expr::Mul(num(0), num(9))), Some(0));
    }

    #[test_guard::test]
    fn operand_order_matters_for_division() {
        assert_eq!(eval(&Expr::Div(num(2), num(8))), Some(0));
        assert_eq!(eval(&Expr::Div(num(8), num(2))), Some(4));
    }

    #[test_guard::test]
    fn division_truncates_towards_zero_for_every_sign_combination() {
        let table = [
            (7, 2, 3),
            (-7, 2, -3),
            (7, -2, -3),
            (-7, -2, 3),
            (1, 3, 0),
            (-1, 3, 0),
            (-6, 3, -2),
        ];
        for (a, b, expected) in table {
            assert_eq!(
                eval(&Expr::Div(num(a), num(b))),
                Some(expected),
                "{a} / {b}"
            );
        }
    }

    #[test_guard::test]
    fn zero_divided_by_a_non_zero_number_is_zero() {
        assert_eq!(eval(&Expr::Div(num(0), num(5))), Some(0));
        assert_eq!(eval(&Expr::Div(num(0), num(-5))), Some(0));
    }

    #[test_guard::test]
    fn dividing_by_zero_directly_fails() {
        assert_eq!(eval(&Expr::Div(num(1), num(0))), None);
        assert_eq!(eval(&Expr::Div(num(0), num(0))), None);
        assert_eq!(eval(&Expr::Div(num(-4), num(0))), None);
    }

    #[test_guard::test]
    fn dividing_by_an_expression_that_is_zero_fails() {
        let zero = Box::new(Expr::Add(num(3), num(-3)));
        assert_eq!(eval(&Expr::Div(num(1), zero)), None);
        assert_eq!(eval(&Expr::Div(num(1), neg(num(0)))), None);
    }

    #[test_guard::test]
    fn division_by_zero_in_the_left_operand_fails() {
        let expr = Expr::Add(Box::new(Expr::Div(num(1), num(0))), num(1));
        assert_eq!(eval(&expr), None);
    }

    #[test_guard::test]
    fn division_by_zero_under_negation_fails() {
        let expr = Expr::Neg(Box::new(Expr::Div(num(1), num(0))));
        assert_eq!(eval(&expr), None);
    }

    #[test_guard::test]
    fn division_by_zero_fails_even_when_multiplied_by_zero() {
        let expr = Expr::Mul(num(0), Box::new(Expr::Div(num(1), num(0))));
        assert_eq!(eval(&expr), None);
    }

    #[test_guard::test]
    fn division_by_zero_deep_inside_fails() {
        let mut expr = Expr::Div(num(1), num(0));
        for i in 0..200 {
            expr = if i % 2 == 0 {
                Expr::Add(Box::new(expr), num(1))
            } else {
                Expr::Mul(num(2), Box::new(expr))
            };
        }
        assert_eq!(eval(&expr), None);
    }

    #[test_guard::test]
    fn division_of_nested_results_truncates() {
        // (-(3 * 3)) / (1 + 1) = -9 / 2 = -4
        let expr = Expr::Div(
            neg(Box::new(Expr::Mul(num(3), num(3)))),
            Box::new(Expr::Add(num(1), num(1))),
        );
        assert_eq!(eval(&expr), Some(-4));
    }

    #[test_guard::test]
    fn deeply_nested_sum() {
        let mut expr = Expr::Num(0);
        for i in 1..=1000 {
            expr = Expr::Add(Box::new(expr), num(i));
        }
        assert_eq!(eval(&expr), Some(500_500));
    }

    #[test_guard::test]
    fn deeply_nested_negations_alternate_the_sign() {
        let mut even = Expr::Num(3);
        for _ in 0..500 {
            even = Expr::Neg(Box::new(even));
        }
        let odd = Expr::Neg(Box::new(even.clone()));
        assert_eq!((eval(&even), eval(&odd)), (Some(3), Some(-3)));
    }

    #[test_guard::test]
    fn render_a_number_as_it_is() {
        assert_eq!(render(&Expr::Num(0)), "0");
        assert_eq!(render(&Expr::Num(42)), "42");
        assert_eq!(render(&Expr::Num(-7)), "-7");
        assert_eq!(render(&Expr::Num(i64::MIN)), "-9223372036854775808");
    }

    #[test_guard::test]
    fn render_each_operator() {
        assert_eq!(render(&Expr::Add(num(1), num(2))), "(1 + 2)");
        assert_eq!(render(&Expr::Mul(num(3), num(4))), "(3 * 4)");
        assert_eq!(render(&Expr::Div(num(5), num(6))), "(5 / 6)");
    }

    #[test_guard::test]
    fn render_keeps_the_operand_order() {
        assert_eq!(render(&Expr::Div(num(9), num(2))), "(9 / 2)");
        assert_eq!(render(&Expr::Add(num(2), num(1))), "(2 + 1)");
    }

    #[test_guard::test]
    fn render_negation_without_parentheses() {
        assert_eq!(render(&Expr::Neg(num(3))), "-3");
        assert_eq!(render(&Expr::Neg(num(-3))), "--3");
        assert_eq!(render(&Expr::Neg(neg(num(3)))), "--3");
    }

    #[test_guard::test]
    fn render_negation_of_an_operation() {
        let expr = Expr::Neg(Box::new(Expr::Add(num(1), num(2))));
        assert_eq!(render(&expr), "-(1 + 2)");
    }

    #[test_guard::test]
    fn render_nests_on_both_sides() {
        let expr = Expr::Div(
            Box::new(Expr::Add(num(1), num(-2))),
            Box::new(Expr::Mul(num(3), neg(num(4)))),
        );
        assert_eq!(render(&expr), "((1 + -2) / (3 * -4))");
    }

    #[test_guard::test]
    fn render_deeply_nested_left_chain() {
        let mut expr = Expr::Num(1);
        for _ in 0..3 {
            expr = Expr::Add(Box::new(expr), num(1));
        }
        assert_eq!(render(&expr), "(((1 + 1) + 1) + 1)");
    }
}
