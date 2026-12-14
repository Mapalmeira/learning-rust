use std::fmt;

/// Why a bank operation was refused.
#[derive(Debug, PartialEq)]
pub enum BankError {
    /// The amount is zero.
    ZeroAmount,
    /// The balance is too low. It holds the balance and the requested amount.
    InsufficientFunds { balance: u64, requested: u64 },
}

/// Exercise 11a. Prints `amount must be positive` or `cannot withdraw <requested> from a balance of <balance>`.
impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// An account that refuses invalid operations with an explanation.
#[derive(Debug, Default)]
pub struct Account {
    pub balance: u64,
}

impl Account {
    /// Exercise 11b. Adds `amount` to the balance. A zero amount is refused.
    pub fn deposit(&mut self, amount: u64) -> Result<(), BankError> {
        todo!()
    }

    /// Exercise 11c. Takes `amount` out and returns the new balance.
    /// A zero amount or an amount above the balance is refused and leaves the balance unchanged.
    pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn deposit_then_withdraw() {
        let mut account = Account::default();
        account.deposit(100).unwrap();
        assert_eq!(account.withdraw(30), Ok(70));
    }

    #[test_guard::test]
    fn zero_amounts_are_refused() {
        let mut account = Account::default();
        assert_eq!(
            (account.deposit(0), account.withdraw(0)),
            (Err(BankError::ZeroAmount), Err(BankError::ZeroAmount))
        );
    }

    #[test_guard::test]
    fn overdraft_is_refused_and_explained() {
        let mut account = Account { balance: 50 };
        let error = account.withdraw(80).unwrap_err();
        assert_eq!(
            (error.to_string(), account.balance),
            ("cannot withdraw 80 from a balance of 50".to_string(), 50)
        );
    }

    #[test_guard::test]
    fn zero_amount_message() {
        assert_eq!(BankError::ZeroAmount.to_string(), "amount must be positive");
    }

    #[test_guard::test]
    fn insufficient_funds_message_uses_both_numbers() {
        let error = BankError::InsufficientFunds {
            balance: 3,
            requested: 1000,
        };
        assert_eq!(
            error.to_string(),
            "cannot withdraw 1000 from a balance of 3"
        );
    }

    #[test_guard::test]
    fn insufficient_funds_message_shows_large_numbers_in_full() {
        let error = BankError::InsufficientFunds {
            balance: 0,
            requested: u64::MAX,
        };
        assert_eq!(
            error.to_string(),
            "cannot withdraw 18446744073709551615 from a balance of 0"
        );
    }

    #[test_guard::test]
    fn deposit_adds_to_the_balance() {
        let mut account = Account { balance: 5 };
        assert_eq!(account.deposit(7), Ok(()));
        assert_eq!(account.balance, 12);
    }

    #[test_guard::test]
    fn deposits_accumulate() {
        let mut account = Account::default();
        account.deposit(1).unwrap();
        account.deposit(2).unwrap();
        assert_eq!(account.balance, 3);
    }

    #[test_guard::test]
    fn refused_deposit_leaves_the_balance_unchanged() {
        let mut account = Account { balance: 9 };
        assert_eq!(account.deposit(0), Err(BankError::ZeroAmount));
        assert_eq!(account.balance, 9);
    }

    #[test_guard::test]
    fn withdraw_updates_the_balance_and_returns_it() {
        let mut account = Account { balance: 100 };
        assert_eq!(account.withdraw(1), Ok(99));
        assert_eq!(account.balance, 99);
        assert_eq!(account.withdraw(99), Ok(0));
        assert_eq!(account.balance, 0);
    }

    #[test_guard::test]
    fn withdraw_of_the_whole_balance_is_allowed() {
        let mut account = Account { balance: 50 };
        assert_eq!(account.withdraw(50), Ok(0));
    }

    #[test_guard::test]
    fn withdraw_of_one_more_than_the_balance_is_refused() {
        let mut account = Account { balance: 50 };
        assert_eq!(
            account.withdraw(51),
            Err(BankError::InsufficientFunds {
                balance: 50,
                requested: 51
            })
        );
        assert_eq!(account.balance, 50);
    }

    #[test_guard::test]
    fn withdraw_from_an_empty_account_is_refused() {
        let mut account = Account::default();
        assert_eq!(
            account.withdraw(5),
            Err(BankError::InsufficientFunds {
                balance: 0,
                requested: 5
            })
        );
        assert_eq!(account.balance, 0);
    }

    #[test_guard::test]
    fn zero_withdrawal_is_a_zero_amount_error_and_changes_nothing() {
        for balance in [0, 10] {
            let mut account = Account { balance };
            assert_eq!(
                account.withdraw(0),
                Err(BankError::ZeroAmount),
                "balance {balance}"
            );
            assert_eq!(account.balance, balance);
        }
    }

    #[test_guard::test]
    fn account_works_after_a_refused_operation() {
        let mut account = Account { balance: 10 };
        account.withdraw(11).unwrap_err();
        account.deposit(0).unwrap_err();
        assert_eq!(account.withdraw(4), Ok(6));
    }

    #[test_guard::test]
    fn account_handles_the_largest_balances() {
        let mut account = Account { balance: u64::MAX };
        assert_eq!(account.withdraw(1), Ok(u64::MAX - 1));
        assert_eq!(account.withdraw(u64::MAX - 1), Ok(0));
        assert_eq!(
            account.withdraw(u64::MAX),
            Err(BankError::InsufficientFunds {
                balance: 0,
                requested: u64::MAX
            })
        );
    }
}
