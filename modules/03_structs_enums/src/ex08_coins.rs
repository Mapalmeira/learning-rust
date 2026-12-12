/// A coin and its value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coin {
    /// 1 cent.
    Penny,
    /// 5 cents.
    Nickel,
    /// 10 cents.
    Dime,
    /// 25 cents.
    Quarter,
}

/// Exercise 8a. Returns the value of `coin` in cents.
pub fn value_in_cents(coin: Coin) -> u32 {
    todo!()
}

/// Exercise 8b. Returns the total value of `coins` in cents.
///
/// Review of module 2: the coins are borrowed as a slice. `Coin` is `Copy`, so `*coin` gives a value.
pub fn total_cents(coins: &[Coin]) -> u32 {
    todo!()
}

/// Exercise 8c. Counts the quarters in `coins`.
///
/// Compare with `==`, which works because `Coin` derives `PartialEq`, or use the `matches!` macro.
pub fn count_quarters(coins: &[Coin]) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_coin_has_its_value() {
        assert_eq!(
            [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter].map(value_in_cents),
            [1, 5, 10, 25]
        );
    }

    #[test]
    fn total_adds_all_coins() {
        assert_eq!(total_cents(&[Coin::Quarter, Coin::Dime, Coin::Penny, Coin::Penny]), 37);
    }

    #[test]
    fn total_of_no_coins() {
        assert_eq!(total_cents(&[]), 0);
    }

    #[test]
    fn quarters_are_counted() {
        assert_eq!(count_quarters(&[Coin::Quarter, Coin::Dime, Coin::Quarter]), 2);
    }
}
