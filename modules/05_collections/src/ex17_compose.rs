/// Exercise 17. Returns a closure that applies `f`, then `g` to the result: `compose(f, g)(x)` is `g(f(x))`.
///
/// Review of exercise 6: closures taken as parameters and a closure returned. The returned closure
/// must own `f` and `g`, so write it with `move`.
pub fn compose(f: impl Fn(i32) -> i32, g: impl Fn(i32) -> i32) -> impl Fn(i32) -> i32 {
    move |x| {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_applies_f_first() {
        let add_one_then_double = compose(|x| x + 1, |x| x * 2);
        assert_eq!(add_one_then_double(5), 12);
    }

    #[test]
    fn compose_in_the_other_order() {
        let double_then_add_one = compose(|x| x * 2, |x| x + 1);
        assert_eq!(double_then_add_one(5), 11);
    }

    #[test]
    fn composed_closure_captures_values() {
        let offset = 100;
        let shifted = compose(move |x| x + offset, |x| -x);
        assert_eq!(shifted(1), -101);
    }
}
