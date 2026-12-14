/// Exercise 16. Returns a closure that returns 1, then 2, then 3, and so on, one more at each call.
pub fn make_counter() -> impl FnMut() -> u32 {
    move || todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn counter_counts_up() {
        let mut next = make_counter();
        assert_eq!((next(), next(), next()), (1, 2, 3));
    }

    #[test_guard::test]
    fn counters_are_independent() {
        let mut first = make_counter();
        let mut second = make_counter();
        first();
        first();
        assert_eq!((first(), second()), (3, 1));
    }

    #[test_guard::test]
    fn counter_starts_at_one() {
        let mut next = make_counter();
        assert_eq!(next(), 1);
    }

    #[test_guard::test]
    fn counter_never_repeats_a_value() {
        let mut next = make_counter();
        let values: Vec<u32> = (0..100).map(|_| next()).collect();
        assert_eq!(values, (1..=100).collect::<Vec<u32>>());
    }

    #[test_guard::test]
    fn counter_keeps_counting_after_many_calls() {
        let mut next = make_counter();
        for _ in 0..999 {
            next();
        }
        assert_eq!(next(), 1000);
    }

    #[test_guard::test]
    fn a_new_counter_starts_again_at_one() {
        let mut old = make_counter();
        old();
        old();
        let mut fresh = make_counter();
        assert_eq!((fresh(), old()), (1, 3));
    }

    #[test_guard::test]
    fn counters_interleaved_keep_their_own_state() {
        let mut a = make_counter();
        let mut b = make_counter();
        let calls = [a(), b(), b(), a(), b(), a()];
        assert_eq!(calls, [1, 1, 2, 2, 3, 3]);
    }

    #[test_guard::test]
    fn counter_state_moves_with_the_closure() {
        let mut next = make_counter();
        next();
        let mut moved = next;
        assert_eq!(moved(), 2);
    }

    #[test_guard::test]
    fn counter_can_be_passed_to_a_function_by_mutable_reference() {
        fn call_twice(f: &mut impl FnMut() -> u32) -> (u32, u32) {
            (f(), f())
        }
        let mut next = make_counter();
        assert_eq!(call_twice(&mut next), (1, 2));
        assert_eq!(next(), 3);
    }
}
