/// A bank account that holds a whole number of cents and can never go below zero.
#[derive(Debug, PartialEq)]
pub struct BankAccount {
    owner: String,
    balance: u64,
}

impl BankAccount {
    /// Exercise 15a. Opens an account for `owner` with a balance of 0.
    ///
    /// Review of module 2: the account must own its name, so convert the `&str` into a `String`.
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
    pub fn deposit(&mut self, amount: u64) {
        todo!()
    }

    /// Exercise 15e. Takes `amount` cents out and returns the new balance,
    /// or returns `None` and changes nothing when the balance is too low.
    ///
    /// `u64::checked_sub` returns `None` instead of overflowing.
    pub fn withdraw(&mut self, amount: u64) -> Option<u64> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_account_is_empty() {
        let account = BankAccount::open("Ada");
        assert_eq!((account.owner(), account.balance()), ("Ada", 0));
    }

    #[test]
    fn deposit_and_withdraw() {
        let mut account = BankAccount::open("Ada");
        account.deposit(500);
        assert_eq!((account.withdraw(200), account.balance()), (Some(300), 300));
    }

    #[test]
    fn withdraw_more_than_the_balance_fails() {
        let mut account = BankAccount::open("Ada");
        account.deposit(100);
        assert_eq!((account.withdraw(101), account.balance()), (None, 100));
    }
}
