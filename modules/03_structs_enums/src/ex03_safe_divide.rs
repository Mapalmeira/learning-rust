/// Exercise 3. Divides `a` by `b`, or returns `None` when `b` is zero.
///
/// `Option<T>` replaces `null`: the type tells the caller that a value may be missing.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide_returns_the_quotient() {
        assert_eq!(safe_divide(7, 2), Some(3));
    }

    #[test]
    fn divide_by_zero_returns_none() {
        assert_eq!(safe_divide(7, 0), None);
    }
}
