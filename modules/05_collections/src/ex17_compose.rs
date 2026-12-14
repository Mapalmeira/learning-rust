/// Exercise 17. Returns a closure that applies `f`, then `g` to the result: `compose(f, g)(x)` is `g(f(x))`.
pub fn compose(f: impl Fn(i32) -> i32, g: impl Fn(i32) -> i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test_guard::test]
    fn compose_applies_f_first() {
        let add_one_then_double = compose(|x| x + 1, |x| x * 2);
        assert_eq!(add_one_then_double(5), 12);
    }

    #[test_guard::test]
    fn compose_in_the_other_order() {
        let double_then_add_one = compose(|x| x * 2, |x| x + 1);
        assert_eq!(double_then_add_one(5), 11);
    }

    #[test_guard::test]
    fn composed_closure_captures_values() {
        let offset = 100;
        let shifted = compose(move |x| x + offset, |x| -x);
        assert_eq!(shifted(1), -101);
    }

    #[test_guard::test]
    fn composed_closure_can_be_called_repeatedly() {
        let h = compose(|x| x + 1, |x| x * 10);
        assert_eq!((h(1), h(1), h(2)), (20, 20, 30));
    }

    #[test_guard::test]
    fn composed_closures_from_separate_calls_are_independent() {
        let inc_then_double = compose(|x| x + 1, |x| x * 2);
        let double_then_inc = compose(|x| x * 2, |x| x + 1);
        assert_eq!(
            (inc_then_double(3), double_then_inc(3), inc_then_double(3)),
            (8, 7, 8)
        );
    }

    #[test_guard::test]
    fn compose_with_the_identity_on_either_side() {
        let left = compose(|x| x, |x| x - 4);
        let right = compose(|x| x - 4, |x| x);
        assert_eq!((left(10), right(10)), (6, 6));
    }

    #[test_guard::test]
    fn compose_with_negative_numbers() {
        let h = compose(|x| x * x, |x| x - 10);
        assert_eq!((h(-3), h(0)), (-1, -10));
    }

    #[test_guard::test]
    fn compose_applies_each_function_once_per_call() {
        let f_calls = Cell::new(0);
        let g_calls = Cell::new(0);
        let h = compose(
            |x| {
                f_calls.set(f_calls.get() + 1);
                x
            },
            |x| {
                g_calls.set(g_calls.get() + 1);
                x
            },
        );
        h(1);
        h(2);
        assert_eq!((f_calls.get(), g_calls.get()), (2, 2));
    }

    #[test_guard::test]
    fn compose_passes_the_result_of_f_to_g() {
        let h = compose(|x| x + 2, |x| x * x);
        assert_eq!(h(3), 25);
    }

    #[test_guard::test]
    fn composition_can_be_nested() {
        let h = compose(compose(|x| x + 1, |x| x * 2), |x| x - 3);
        assert_eq!(h(5), 9);
    }

    #[test_guard::test]
    fn compose_with_returned_closures_of_both_sides() {
        let h = compose(|x| x - 1, compose(|x| x * 2, |x| x + 1));
        assert_eq!(h(4), 7);
    }
}
