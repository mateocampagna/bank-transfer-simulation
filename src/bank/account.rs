use crate::bank::account;

#[derive(Debug, PartialEq, Clone)]
pub struct Account {
    pub name:String,
    pub id: u64,
    pub balance: f64,
}

#[derive(Debug)]
pub enum AccountError {
    InsufficientFunds,
    InvalidAmount,
}

impl Account {
    pub fn new(name: String, id: u64, balance: f64) -> Self {
        Account { name, id, balance }
    }

    pub fn debit(&mut self, amount: f64) -> Result<(), AccountError> {
        if amount <= 0.0 {
            return Err(AccountError::InvalidAmount);
        } else if amount > self.balance {
            return Err(AccountError::InsufficientFunds);
        }
        self.balance -= amount;
        Ok(())
    }

    pub fn credit(&mut self, amount: f64) -> Result<(), AccountError> {
        if amount <= 0.0 {
            return Err(AccountError::InvalidAmount);
        }
        self.balance += amount;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- debit ---

    #[test]
    fn debit_reduces_balance() {
        let mut acc = Account::new("Alice".to_string(), 1, 100.0);
        acc.debit(30.0).unwrap();
        assert_eq!(acc.balance, 70.0);
    }

    #[test]
    fn debit_exact_balance_succeeds() {
        let mut acc = Account::new("Alice".to_string(), 1, 50.0);
        assert!(acc.debit(50.0).is_ok());
        assert_eq!(acc.balance, 0.0);
    }

    #[test]
    fn debit_insufficient_funds_returns_error() {
        let mut acc = Account::new("Alice".to_string(), 1, 10.0);
        let result = acc.debit(50.0);
        assert!(matches!(result, Err(AccountError::InsufficientFunds)));
    }

    #[test]
    fn debit_zero_returns_error() {
        let mut acc = Account::new("Alice".to_string().to_string(), 1, 100.0);
        let result = acc.debit(0.0);
        assert!(matches!(result, Err(AccountError::InvalidAmount)));
    }

    #[test]
    fn debit_negative_returns_error() {
        let mut acc = Account::new("Alice".to_string().to_string(), 1, 100.0);
        let result = acc.debit(-10.0);
        assert!(matches!(result, Err(AccountError::InvalidAmount)));
    }

    // --- credit ---

    #[test]
    fn credit_increases_balance() {
        let mut acc = Account::new("Alice".to_string().to_string(), 1, 100.0);
        acc.credit(50.0).unwrap();
        assert_eq!(acc.balance, 150.0);
    }

    #[test]
    fn credit_zero_returns_error() {
        let mut acc = Account::new("Alice".to_string().to_string(), 1, 100.0);
        assert!(matches!(acc.credit(0.0), Err(AccountError::InvalidAmount)));
    }
    #[test]
    fn debit_does_not_modify_balance_on_error() {
        // si el debit falla, el balance no debe haber cambiado
        let mut acc = Account::new("Alice".to_string(), 1, 10.0);
        let _ = acc.debit(50.0);
        assert_eq!(acc.balance, 10.0);
    }

    #[test]
    fn credit_negative_returns_error() {
        let mut acc = Account::new("Alice".to_string(), 1, 100.0);
        assert!(matches!(acc.credit(-10.0), Err(AccountError::InvalidAmount)));
    }
}