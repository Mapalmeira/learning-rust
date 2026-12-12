/// Exercise 6a. Returns a closure that adds `amount` to its argument.
///
/// The closure captures `amount`. Because it is returned, it must take ownership of it with `move`.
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

    #[test]
    fn adder_adds_its_amount() {
        assert_eq!(make_adder(5)(10), 15);
    }

    #[test]
    fn apply_twice_with_a_closure() {
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
    }

    #[test]
    fn apply_twice_with_a_returned_closure() {
        assert_eq!(apply_twice(make_adder(4), 0), 8);
    }
}
