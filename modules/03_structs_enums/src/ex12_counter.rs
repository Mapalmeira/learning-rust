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

    #[test]
    fn new_counter_starts_at_zero() {
        assert_eq!(Counter::new(3).get(), 0);
    }

    #[test]
    fn counter_stops_at_its_maximum() {
        let mut counter = Counter::new(2);
        let results = (counter.increment(), counter.increment(), counter.increment());
        assert_eq!((results, counter.get()), ((true, true, false), 2));
    }

    #[test]
    fn reset_goes_back_to_zero() {
        let mut counter = Counter::new(5);
        counter.increment();
        counter.reset();
        assert_eq!(counter.get(), 0);
    }
}
