/// Exercise 11. Returns `base` raised to the power `exp`, so `power(2, 10)` is `1024`.
///
/// Do not call `i64::pow`: write the computation yourself. Any number to the power 0 is 1.
pub fn power(base: i64, exp: u32) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_of_two() {
        assert_eq!(power(2, 10), 1024);
    }

    #[test]
    fn power_zero_is_one() {
        assert_eq!((power(5, 0), power(0, 0)), (1, 1));
    }

    #[test]
    fn negative_base_alternates_sign() {
        assert_eq!((power(-3, 3), power(-3, 4)), (-27, 81));
    }
}
