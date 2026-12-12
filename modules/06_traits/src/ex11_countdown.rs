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

/// Exercise 11. Makes `Countdown` an iterator.
///
/// Review of module 5: implementing the single required method `next` gives every iterator method
/// for free (`map`, `filter`, `sum`, `collect`...). Return `None` once the count reaches 0.
impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_yields_numbers_down_to_one() {
        assert_eq!(Countdown::new(3).collect::<Vec<_>>(), vec![3, 2, 1]);
    }

    #[test]
    fn countdown_from_zero_is_empty() {
        assert_eq!(Countdown::new(0).next(), None);
    }

    #[test]
    fn countdown_works_with_iterator_methods() {
        let even_sum: u32 = Countdown::new(10).filter(|n| n % 2 == 0).sum();
        assert_eq!(even_sum, 30);
    }
}
