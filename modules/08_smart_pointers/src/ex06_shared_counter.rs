use std::cell::RefCell;
use std::rc::Rc;

/// Exercise 6. Returns two closures that share one counter starting at 0:
/// the first adds 1 to it, the second reads it.
pub fn shared_counter() -> (impl Fn(), impl Fn() -> u32) {
    (move || todo!(), move || todo!())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn reader_sees_the_increments() {
        let (increment, read) = shared_counter();
        increment();
        increment();
        assert_eq!(read(), 2);
    }

    #[test_guard::test]
    fn counter_starts_at_zero() {
        let (_increment, read) = shared_counter();
        assert_eq!(read(), 0);
    }

    #[test_guard::test]
    fn counters_are_independent() {
        let (increment_a, read_a) = shared_counter();
        let (_increment_b, read_b) = shared_counter();
        increment_a();
        assert_eq!((read_a(), read_b()), (1, 0));
    }

    #[test_guard::test]
    fn counter_counts_every_increment() {
        let (increment, read) = shared_counter();
        for _ in 0..1000 {
            increment();
        }
        assert_eq!(read(), 1000);
    }

    #[test_guard::test]
    fn increment_adds_exactly_one() {
        let (increment, read) = shared_counter();
        increment();
        assert_eq!(read(), 1);
    }

    #[test_guard::test]
    fn reading_does_not_change_the_counter() {
        let (increment, read) = shared_counter();
        increment();
        assert_eq!((read(), read(), read()), (1, 1, 1));
    }

    #[test_guard::test]
    fn reader_follows_increments_made_after_an_earlier_read() {
        let (increment, read) = shared_counter();
        assert_eq!(read(), 0);
        increment();
        assert_eq!(read(), 1);
        increment();
        assert_eq!(read(), 2);
    }

    #[test_guard::test]
    fn the_second_counter_is_not_affected_by_the_first_one_and_back() {
        let (increment_a, read_a) = shared_counter();
        let (increment_b, read_b) = shared_counter();
        increment_b();
        increment_b();
        increment_a();
        assert_eq!((read_a(), read_b()), (1, 2));
    }

    #[test_guard::test]
    fn closures_work_after_being_moved() {
        let (increment, read) = shared_counter();
        let boxed: Box<dyn Fn()> = Box::new(increment);
        boxed();
        boxed();
        assert_eq!(read(), 2);
    }
}
