/// Exercise 16. Returns a closure that returns 1, then 2, then 3, and so on, one more at each call.
pub fn make_counter() -> impl FnMut() -> u32 {
    move || todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_counts_up() {
        let mut next = make_counter();
        assert_eq!((next(), next(), next()), (1, 2, 3));
    }

    #[test]
    fn counters_are_independent() {
        let mut first = make_counter();
        let mut second = make_counter();
        first();
        first();
        assert_eq!((first(), second()), (3, 1));
    }
}
