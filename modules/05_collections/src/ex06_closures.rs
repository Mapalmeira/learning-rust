/// Exercise 6a. Returns a closure that adds `amount` to its argument.
pub fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}

/// Exercise 6b. Applies `f` to `x`, then applies `f` again to the result.
pub fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn adder_adds_its_amount() {
        assert_eq!(make_adder(5)(10), 15);
    }

    #[test_guard::test]
    fn apply_twice_with_a_closure() {
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
    }

    #[test_guard::test]
    fn apply_twice_with_a_returned_closure() {
        assert_eq!(apply_twice(make_adder(4), 0), 8);
    }

    #[test_guard::test]
    fn adder_with_a_negative_amount() {
        assert_eq!(make_adder(-5)(3), -2);
    }

    #[test_guard::test]
    fn adder_with_a_negative_argument() {
        assert_eq!(make_adder(5)(-8), -3);
    }

    #[test_guard::test]
    fn adder_of_zero_returns_its_argument() {
        assert_eq!((make_adder(0)(0), make_adder(0)(41)), (0, 41));
    }

    #[test_guard::test]
    fn adder_can_be_called_repeatedly() {
        let add = make_adder(2);
        assert_eq!((add(1), add(1), add(10)), (3, 3, 12));
    }

    #[test_guard::test]
    fn adders_made_by_separate_calls_are_independent() {
        let add_one = make_adder(1);
        let add_hundred = make_adder(100);
        assert_eq!((add_one(0), add_hundred(0), add_one(0)), (1, 100, 1));
    }

    #[test_guard::test]
    fn adder_reaches_the_maximum_value() {
        assert_eq!(make_adder(1)(i32::MAX - 1), i32::MAX);
    }

    #[test_guard::test]
    fn adder_reaches_the_minimum_value() {
        assert_eq!(make_adder(-1)(i32::MIN + 1), i32::MIN);
    }

    #[test_guard::test]
    fn apply_twice_applies_exactly_two_times() {
        assert_eq!(apply_twice(|x| x + 1, 0), 2);
    }

    #[test_guard::test]
    fn apply_twice_feeds_the_first_result_into_the_second_call() {
        assert_eq!(apply_twice(|x| x * x, 3), 81);
    }

    #[test_guard::test]
    fn apply_twice_with_the_identity_returns_the_argument() {
        assert_eq!(apply_twice(|x| x, -7), -7);
    }

    #[test_guard::test]
    fn apply_twice_with_negation_returns_the_argument() {
        assert_eq!(apply_twice(|x| -x, 9), 9);
    }

    #[test_guard::test]
    fn apply_twice_with_a_closure_capturing_a_value() {
        let offset = 10;
        assert_eq!(apply_twice(|x| x - offset, 0), -20);
    }
}
