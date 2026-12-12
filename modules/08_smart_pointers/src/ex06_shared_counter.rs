use std::cell::RefCell;
use std::rc::Rc;

/// Exercise 6. Returns two closures that share one counter starting at 0:
/// the first adds 1 to it, the second reads it.
///
/// Review of module 5: closures capture with `move`. Both closures must own the same counter,
/// so wrap it in `Rc<RefCell<u32>>` and give each closure its own `Rc::clone`.
/// The closures only need `&self` access, so they are `Fn` even though they change the counter.
pub fn shared_counter() -> (impl Fn(), impl Fn() -> u32) {
    (move || todo!(), move || todo!())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_sees_the_increments() {
        let (increment, read) = shared_counter();
        increment();
        increment();
        assert_eq!(read(), 2);
    }

    #[test]
    fn counter_starts_at_zero() {
        let (_increment, read) = shared_counter();
        assert_eq!(read(), 0);
    }

    #[test]
    fn counters_are_independent() {
        let (increment_a, read_a) = shared_counter();
        let (_increment_b, read_b) = shared_counter();
        increment_a();
        assert_eq!((read_a(), read_b()), (1, 0));
    }
}
