/// A counter that can go up to a maximum and no further.
#[derive(Debug)]
pub struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    /// Exercise 12a. Creates a counter at 0 that stops at `max`.
    pub fn new(max: u32) -> Self {
        todo!()
    }

    /// Exercise 12b. Adds 1 and returns `true`, or returns `false` and changes nothing when the counter is at its maximum.
    pub fn increment(&mut self) -> bool {
        todo!()
    }

    /// Exercise 12c. Returns the current count.
    ///
    /// The fields are private, so code outside this module can read the count only through this method.
    pub fn get(&self) -> u32 {
        todo!()
    }

    /// Exercise 12d. Puts the counter back to 0.
    pub fn reset(&mut self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn new_counter_starts_at_zero() {
        assert_eq!(Counter::new(3).get(), 0);
    }

    #[test_guard::test]
    fn counter_stops_at_its_maximum() {
        let mut counter = Counter::new(2);
        let results = (
            counter.increment(),
            counter.increment(),
            counter.increment(),
        );
        assert_eq!((results, counter.get()), ((true, true, false), 2));
    }

    #[test_guard::test]
    fn reset_goes_back_to_zero() {
        let mut counter = Counter::new(5);
        counter.increment();
        counter.reset();
        assert_eq!(counter.get(), 0);
    }

    #[test_guard::test]
    fn increment_adds_one_each_time() {
        let mut counter = Counter::new(10);
        counter.increment();
        assert_eq!(counter.get(), 1);
        counter.increment();
        counter.increment();
        assert_eq!(counter.get(), 3);
    }

    #[test_guard::test]
    fn counter_with_maximum_zero_cannot_increment() {
        let mut counter = Counter::new(0);
        assert_eq!((counter.increment(), counter.get()), (false, 0));
    }

    #[test_guard::test]
    fn counter_with_maximum_one_accepts_a_single_increment() {
        let mut counter = Counter::new(1);
        assert_eq!((counter.increment(), counter.get()), (true, 1));
        assert_eq!((counter.increment(), counter.get()), (false, 1));
    }

    #[test_guard::test]
    fn refused_increments_leave_the_counter_at_its_maximum() {
        let mut counter = Counter::new(2);
        counter.increment();
        counter.increment();
        for _ in 0..5 {
            assert!(!counter.increment());
        }
        assert_eq!(counter.get(), 2);
    }

    #[test_guard::test]
    fn counter_reaches_a_maximum_of_u32_max() {
        let mut counter = Counter::new(u32::MAX);
        assert_eq!((counter.increment(), counter.get()), (true, 1));
    }

    #[test_guard::test]
    fn reset_at_the_maximum_allows_counting_again() {
        let mut counter = Counter::new(2);
        counter.increment();
        counter.increment();
        counter.reset();
        assert_eq!(counter.get(), 0);
        assert_eq!((counter.increment(), counter.get()), (true, 1));
        assert_eq!((counter.increment(), counter.get()), (true, 2));
        assert_eq!((counter.increment(), counter.get()), (false, 2));
    }

    #[test_guard::test]
    fn reset_keeps_the_maximum() {
        let mut counter = Counter::new(3);
        counter.reset();
        let results = [
            counter.increment(),
            counter.increment(),
            counter.increment(),
            counter.increment(),
        ];
        assert_eq!(results, [true, true, true, false]);
    }

    #[test_guard::test]
    fn reset_of_a_new_counter_changes_nothing() {
        let mut counter = Counter::new(4);
        counter.reset();
        assert_eq!(counter.get(), 0);
    }

    #[test_guard::test]
    fn counters_do_not_share_state() {
        let mut first = Counter::new(5);
        let second = Counter::new(5);
        first.increment();
        assert_eq!((first.get(), second.get()), (1, 0));
    }
}
