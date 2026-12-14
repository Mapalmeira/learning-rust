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
pub fn total_cents(coins: &[Coin]) -> u32 {
    todo!()
}

/// Exercise 8c. Counts the quarters in `coins`.
pub fn count_quarters(coins: &[Coin]) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn each_coin_has_its_value() {
        assert_eq!(
            [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter].map(value_in_cents),
            [1, 5, 10, 25]
        );
    }

    #[test_guard::test]
    fn total_adds_all_coins() {
        assert_eq!(
            total_cents(&[Coin::Quarter, Coin::Dime, Coin::Penny, Coin::Penny]),
            37
        );
    }

    #[test_guard::test]
    fn total_of_no_coins() {
        assert_eq!(total_cents(&[]), 0);
    }

    #[test_guard::test]
    fn quarters_are_counted() {
        assert_eq!(
            count_quarters(&[Coin::Quarter, Coin::Dime, Coin::Quarter]),
            2
        );
    }

    #[test_guard::test]
    fn penny_is_worth_one_cent() {
        assert_eq!(value_in_cents(Coin::Penny), 1);
    }

    #[test_guard::test]
    fn nickel_is_worth_five_cents() {
        assert_eq!(value_in_cents(Coin::Nickel), 5);
    }

    #[test_guard::test]
    fn dime_is_worth_ten_cents() {
        assert_eq!(value_in_cents(Coin::Dime), 10);
    }

    #[test_guard::test]
    fn quarter_is_worth_twenty_five_cents() {
        assert_eq!(value_in_cents(Coin::Quarter), 25);
    }

    #[test_guard::test]
    fn total_of_one_coin() {
        assert_eq!(total_cents(&[Coin::Nickel]), 5);
    }

    #[test_guard::test]
    fn total_of_one_coin_of_each_kind() {
        let coins = [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter];
        assert_eq!(total_cents(&coins), 41);
    }

    #[test_guard::test]
    fn total_counts_repeated_coins_each_time() {
        assert_eq!(total_cents(&[Coin::Dime; 7]), 70);
        assert_eq!(total_cents(&[Coin::Quarter; 100]), 2500);
    }

    #[test_guard::test]
    fn total_does_not_depend_on_the_order() {
        let forward = [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter];
        let backward = [Coin::Quarter, Coin::Dime, Coin::Nickel, Coin::Penny];
        assert_eq!(total_cents(&forward), total_cents(&backward));
    }

    #[test_guard::test]
    fn no_quarters_in_an_empty_slice() {
        assert_eq!(count_quarters(&[]), 0);
    }

    #[test_guard::test]
    fn no_quarters_among_other_coins() {
        assert_eq!(count_quarters(&[Coin::Penny, Coin::Nickel, Coin::Dime]), 0);
    }

    #[test_guard::test]
    fn only_quarters_are_counted() {
        assert_eq!(count_quarters(&[Coin::Quarter; 5]), 5);
    }

    #[test_guard::test]
    fn quarters_at_both_ends_are_counted() {
        let coins = [Coin::Quarter, Coin::Dime, Coin::Dime, Coin::Quarter];
        assert_eq!(count_quarters(&coins), 2);
    }
}
