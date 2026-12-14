/// Counts down from a number to 1.
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    /// Creates a countdown that yields `from`, `from - 1`, ..., `1`.
    pub fn new(from: u32) -> Self {
        Countdown { remaining: from }
    }
}

/// Exercise 11. Makes `Countdown` an iterator that yields `from`, `from - 1`, ..., `1` and then ends.
impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn countdown_yields_numbers_down_to_one() {
        assert_eq!(Countdown::new(3).collect::<Vec<_>>(), vec![3, 2, 1]);
    }

    #[test_guard::test]
    fn countdown_from_zero_is_empty() {
        assert_eq!(Countdown::new(0).next(), None);
    }

    #[test_guard::test]
    fn countdown_works_with_iterator_methods() {
        let even_sum: u32 = Countdown::new(10).filter(|n| n % 2 == 0).sum();
        assert_eq!(even_sum, 30);
    }

    #[test_guard::test]
    fn countdown_from_zero_collects_nothing() {
        assert_eq!(Countdown::new(0).collect::<Vec<_>>(), Vec::<u32>::new());
    }

    #[test_guard::test]
    fn countdown_from_one_yields_only_one() {
        assert_eq!(Countdown::new(1).collect::<Vec<_>>(), vec![1]);
    }

    #[test_guard::test]
    fn countdown_from_two_yields_two_and_one() {
        assert_eq!(Countdown::new(2).collect::<Vec<_>>(), vec![2, 1]);
    }

    #[test_guard::test]
    fn countdown_never_yields_zero() {
        assert!(Countdown::new(50).all(|n| n >= 1));
    }

    #[test_guard::test]
    fn countdown_yields_each_value_once_in_descending_order() {
        let values: Vec<u32> = Countdown::new(100).collect();
        let expected: Vec<u32> = (1..=100).rev().collect();
        assert_eq!(values, expected);
    }

    #[test_guard::test]
    fn countdown_steps_one_value_at_a_time() {
        let mut countdown = Countdown::new(3);
        assert_eq!(countdown.next(), Some(3));
        assert_eq!(countdown.next(), Some(2));
        assert_eq!(countdown.next(), Some(1));
        assert_eq!(countdown.next(), None);
    }

    #[test_guard::test]
    fn countdown_keeps_returning_none_once_it_is_exhausted() {
        let mut countdown = Countdown::new(1);
        assert_eq!(countdown.next(), Some(1));
        for _ in 0..5 {
            assert_eq!(countdown.next(), None);
        }
    }

    #[test_guard::test]
    fn countdown_from_zero_keeps_returning_none() {
        let mut countdown = Countdown::new(0);
        for _ in 0..3 {
            assert_eq!(countdown.next(), None);
        }
    }

    #[test_guard::test]
    fn countdown_starts_from_the_largest_value() {
        let first_three: Vec<u32> = Countdown::new(u32::MAX).take(3).collect();
        assert_eq!(first_three, vec![u32::MAX, u32::MAX - 1, u32::MAX - 2]);
    }

    #[test_guard::test]
    fn countdown_counts_its_values() {
        assert_eq!(Countdown::new(1000).count(), 1000);
        assert_eq!(Countdown::new(0).count(), 0);
    }

    #[test_guard::test]
    fn countdown_sum_is_the_triangular_number() {
        assert_eq!(Countdown::new(100).sum::<u32>(), 5050);
    }

    #[test_guard::test]
    fn countdown_with_take_and_skip() {
        assert_eq!(
            Countdown::new(10).take(3).collect::<Vec<_>>(),
            vec![10, 9, 8]
        );
        assert_eq!(Countdown::new(5).skip(3).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(
            Countdown::new(3).take(10).collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
    }

    #[test_guard::test]
    fn countdown_with_map_and_enumerate() {
        let doubled: Vec<u32> = Countdown::new(3).map(|n| n * 2).collect();
        assert_eq!(doubled, vec![6, 4, 2]);
        let indexed: Vec<(usize, u32)> = Countdown::new(2).enumerate().collect();
        assert_eq!(indexed, vec![(0, 2), (1, 1)]);
    }

    #[test_guard::test]
    fn countdown_with_zip_and_chain() {
        let pairs: Vec<(u32, u32)> = Countdown::new(3).zip(Countdown::new(2)).collect();
        assert_eq!(pairs, vec![(3, 2), (2, 1)]);
        let chained: Vec<u32> = Countdown::new(2).chain(Countdown::new(2)).collect();
        assert_eq!(chained, vec![2, 1, 2, 1]);
    }

    #[test_guard::test]
    fn countdown_with_step_by_max_min_and_last() {
        assert_eq!(
            Countdown::new(7).step_by(3).collect::<Vec<_>>(),
            vec![7, 4, 1]
        );
        assert_eq!(Countdown::new(7).max(), Some(7));
        assert_eq!(Countdown::new(7).min(), Some(1));
        assert_eq!(Countdown::new(7).last(), Some(1));
        assert_eq!(Countdown::new(0).max(), None);
    }

    #[test_guard::test]
    fn countdown_can_be_consumed_in_two_steps() {
        let mut countdown = Countdown::new(5);
        let first: Vec<u32> = countdown.by_ref().take(2).collect();
        let rest: Vec<u32> = countdown.collect();
        assert_eq!((first, rest), (vec![5, 4], vec![3, 2, 1]));
    }

    #[test_guard::test]
    fn countdown_in_a_for_loop() {
        let mut seen = Vec::new();
        for n in Countdown::new(4) {
            seen.push(n);
        }
        assert_eq!(seen, vec![4, 3, 2, 1]);
    }

    #[test_guard::test]
    fn countdowns_are_independent() {
        let mut a = Countdown::new(3);
        let mut b = Countdown::new(3);
        a.next();
        assert_eq!((a.next(), b.next()), (Some(2), Some(3)));
    }
}
