/// A bank account that holds a whole number of cents and can never go below zero.
#[derive(Debug, PartialEq)]
pub struct BankAccount {
    owner: String,
    balance: u64,
}

impl BankAccount {
    /// Exercise 15a. Opens an account for `owner` with a balance of 0.
    pub fn open(owner: &str) -> Self {
        todo!()
    }

    /// Exercise 15b. Returns the owner's name, borrowed from the account.
    pub fn owner(&self) -> &str {
        todo!()
    }

    /// Exercise 15c. Returns the balance in cents.
    pub fn balance(&self) -> u64 {
        todo!()
    }

    /// Exercise 15d. Adds `amount` cents to the balance.
    ///
    /// The new balance fits in a `u64`.
    pub fn deposit(&mut self, amount: u64) {
        todo!()
    }

    /// Exercise 15e. Takes `amount` cents out and returns the new balance,
    /// or returns `None` and changes nothing when the balance is too low.
    pub fn withdraw(&mut self, amount: u64) -> Option<u64> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn new_account_is_empty() {
        let account = BankAccount::open("Ada");
        assert_eq!((account.owner(), account.balance()), ("Ada", 0));
    }

    #[test_guard::test]
    fn deposit_and_withdraw() {
        let mut account = BankAccount::open("Ada");
        account.deposit(500);
        assert_eq!((account.withdraw(200), account.balance()), (Some(300), 300));
    }

    #[test_guard::test]
    fn withdraw_more_than_the_balance_fails() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        assert_eq!((account.withdraw(101), account.balance()), (None, 100));
    }

    #[test_guard::test]
    fn owner_is_kept_exactly_as_given() {
        assert_eq!(BankAccount::open("Ana María").owner(), "Ana María");
        assert_eq!(BankAccount::open("").owner(), "");
    }

    #[test_guard::test]
    fn accounts_are_independent() {
        let mut first = BankAccount::open("Ada");
        let second = BankAccount::open("Grace");
        first.deposit(10);
        assert_eq!(
            (first.balance(), second.balance(), second.owner()),
            (10, 0, "Grace")
        );
    }

    #[test_guard::test]
    fn deposits_accumulate() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        account.deposit(250);
        account.deposit(0);
        assert_eq!(account.balance(), 350);
    }

    #[test_guard::test]
    fn deposit_does_not_change_the_owner() {
        let mut account = BankAccount::open("Ada");
        account.deposit(1);
        assert_eq!(account.owner(), "Ada");
    }

    #[test_guard::test]
    fn withdraw_the_whole_balance_leaves_zero() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        assert_eq!((account.withdraw(100), account.balance()), (Some(0), 0));
    }

    #[test_guard::test]
    fn withdraw_one_cent_less_than_the_balance() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        assert_eq!((account.withdraw(99), account.balance()), (Some(1), 1));
    }

    #[test_guard::test]
    fn withdraw_zero_returns_the_balance_unchanged() {
        let mut account = BankAccount::open("Ada");
        account.deposit(40);
        assert_eq!((account.withdraw(0), account.balance()), (Some(40), 40));
    }

    #[test_guard::test]
    fn withdraw_from_an_empty_account_fails() {
        let mut account = BankAccount::open("Ada");
        assert_eq!((account.withdraw(1), account.balance()), (None, 0));
    }

    #[test_guard::test]
    fn withdraw_zero_from_an_empty_account_succeeds() {
        let mut account = BankAccount::open("Ada");
        assert_eq!(account.withdraw(0), Some(0));
    }

    #[test_guard::test]
    fn refused_withdrawal_leaves_the_account_unchanged() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        let mut untouched = BankAccount::open("Ada");
        untouched.deposit(100);
        assert_eq!(account.withdraw(101), None);
        assert_eq!(account, untouched);
    }

    #[test_guard::test]
    fn account_still_works_after_a_refused_withdrawal() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        account.withdraw(500);
        assert_eq!(account.withdraw(100), Some(0));
    }

    #[test_guard::test]
    fn withdrawals_return_the_remaining_balance_each_time() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        assert_eq!(
            (account.withdraw(30), account.withdraw(30)),
            (Some(70), Some(40))
        );
    }

    #[test_guard::test]
    fn balance_holds_the_largest_u64() {
        let mut account = BankAccount::open("Ada");
        account.deposit(u64::MAX);
        assert_eq!(account.balance(), u64::MAX);
        assert_eq!(
            (account.withdraw(1), account.balance()),
            (Some(u64::MAX - 1), u64::MAX - 1)
        );
    }

    #[test_guard::test]
    fn withdraw_the_largest_u64_amount() {
        let mut account = BankAccount::open("Ada");
        account.deposit(u64::MAX);
        assert_eq!(account.withdraw(u64::MAX), Some(0));
        assert_eq!(account.withdraw(u64::MAX), None);
    }

    #[test_guard::test]
    fn withdraw_far_above_a_balance_fails() {
        let mut account = BankAccount::open("Ada");
        account.deposit(u64::MAX - 1);
        assert_eq!(
            (account.withdraw(u64::MAX), account.balance()),
            (None, u64::MAX - 1)
        );
    }
}
