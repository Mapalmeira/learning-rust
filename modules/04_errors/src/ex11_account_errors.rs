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
    ///
    /// Review of module 3: a method that takes `&mut self`, now returning a `Result` instead of an `Option`
    /// so that the caller learns why the operation failed.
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

    #[test]
    fn deposit_then_withdraw() {
        let mut account = Account::default();
        account.deposit(100).unwrap();
        assert_eq!(account.withdraw(30), Ok(70));
    }

    #[test]
    fn zero_amounts_are_refused() {
        let mut account = Account::default();
        assert_eq!(
            (account.deposit(0), account.withdraw(0)),
            (Err(BankError::ZeroAmount), Err(BankError::ZeroAmount))
        );
    }

    #[test]
    fn overdraft_is_refused_and_explained() {
        let mut account = Account { balance: 50 };
        let error = account.withdraw(80).unwrap_err();
        assert_eq!(
            (error.to_string(), account.balance),
            ("cannot withdraw 80 from a balance of 50".to_string(), 50)
        );
    }

    #[test]
    fn zero_amount_message() {
        assert_eq!(BankError::ZeroAmount.to_string(), "amount must be positive");
    }
}
