use std::sync::{Arc, Mutex};
use crate::bank::account::Account;
use crate::bank::transfer::{Transfer, TransferError};

pub struct Bank {
    name: String,
    accounts: Vec<Arc<Mutex<Account>>>,
}

#[derive(Debug)]
pub enum BankError {
    AccountNotFound(u64),
    DuplicateAccount(u64),
    TransferError(TransferError),
}

impl From<TransferError> for BankError {
    fn from(e: TransferError) -> Self {
        BankError::TransferError(e)
    }
}

impl Bank {
    pub fn new(name: &str) -> Self {
        Bank {
            name: name.to_string(),
            accounts: Vec::new(),
        }
    }
    pub fn add_account(&mut self, account: Account) -> Result<u64, BankError> {
        let id = account.id;
        if self.accounts.iter().any(|a| a.lock().unwrap().id == id) {
            return Err(BankError::DuplicateAccount(id));
        }
        self.accounts.push(Arc::new(Mutex::new(account)));
        Ok(id)
    }

    pub fn find_account(&self, id: u64) -> Result<Arc<Mutex<Account>>, BankError> {
        self.accounts
            .iter()
            .find(|a| a.lock().unwrap().id == id)
            .map(Arc::clone)
            .ok_or(BankError::AccountNotFound(id))
    }

    pub fn transfer(
        &self,
        from_id: u64,
        to_id: u64,
        amount: f64,
        transaction_id: u64,
    ) -> Result<String, BankError> {
        let from = self.find_account(from_id)?;
        let to = self.find_account(to_id)?;

        let mut tx = Transfer::new(transaction_id, from, to, amount)?;
        let msg = tx.execute()?;
        Ok(msg)
    }

    pub fn print_balances(&self) {
        println!("\n--- {} | Balances ---", self.name);
        for account in &self.accounts {
            let acc = account.lock().unwrap();
            println!("  [{:>3}] {:<20} ${:.2}", acc.id, acc.name, acc.balance);
        }
        println!("----------------------\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::account::Account;

    fn setup_bank() -> Bank {
        let mut bank = Bank::new("Test Bank");
        bank.add_account(Account::new("Mateo".to_string(), 1, 200.0)).unwrap();
        bank.add_account(Account::new("Netflix".to_string(), 2, 0.0)).unwrap();
        bank.add_account(Account::new("YouTube".to_string(), 3, 0.0)).unwrap();
        bank
    }

    #[test]
    fn add_account_succeeds() {
        let mut bank = Bank::new("Test Bank");
        let id = bank.add_account(Account::new("Mateo".to_string(), 1, 100.0)).unwrap();
        assert_eq!(id, 1);
    }

    #[test]
    fn add_duplicate_account_fails() {
        let mut bank = Bank::new("Test Bank");
        bank.add_account(Account::new("Mateo".to_string(), 1, 100.0)).unwrap();
        let result = bank.add_account(Account::new("Mateo".to_string(), 1, 200.0));
        assert!(matches!(result, Err(BankError::DuplicateAccount(1))));
    }

    #[test]
    fn find_account_succeeds() {
        let bank = setup_bank();
        let acc = bank.find_account(1).unwrap();
        assert_eq!(acc.lock().unwrap().name, "Mateo");
    }

    #[test]
    fn find_nonexistent_account_fails() {
        let bank = setup_bank();
        let result = bank.find_account(99);
        assert!(matches!(result, Err(BankError::AccountNotFound(99))));
    }

    #[test]
    fn transfer_moves_funds_correctly() {
        let bank = setup_bank();
        bank.transfer(2, 1, 15.99, 1).unwrap(); // Netflix cobra a Mateo

        let mateo = bank.find_account(1).unwrap();
        let netflix = bank.find_account(2).unwrap();
        assert_eq!(mateo.lock().unwrap().balance, 184.01);
        assert_eq!(netflix.lock().unwrap().balance, 15.99);
    }

    #[test]
    fn transfer_fails_insufficient_funds() {
        let bank = setup_bank();
        let result = bank.transfer(2, 1, 9999.0, 1); // Netflix intenta cobrar mas de lo que tiene Mateo
        assert!(matches!(result, Err(BankError::TransferError(_))));

        // ningun balance se modifico
        assert_eq!(bank.find_account(1).unwrap().lock().unwrap().balance, 200.0);
        assert_eq!(bank.find_account(2).unwrap().lock().unwrap().balance, 0.0);
    }

    #[test]
    fn transfer_to_nonexistent_account_fails() {
        let bank = setup_bank();
        let result = bank.transfer(2, 99, 10.0, 1);
        assert!(matches!(result, Err(BankError::AccountNotFound(99))));
    }

    #[test]
    fn concurrent_transfers_via_bank() {
        use std::sync::{Arc, Mutex};
        use std::thread;

        let bank = Arc::new(Mutex::new(setup_bank()));

        // 5 threads cobran $10 a Mateo via el banco
        let handles: Vec<_> = (0..5).map(|i| {
            let bank = Arc::clone(&bank);
            thread::spawn(move || {
                let bank = bank.lock().unwrap();
                bank.transfer(2, 1, 10.0, i).ok();
            })
        }).collect();

        for h in handles { h.join().unwrap(); }

        let bank = bank.lock().unwrap();
        let mateo_balance = bank.find_account(1).unwrap().lock().unwrap().balance;
        let netflix_balance = bank.find_account(2).unwrap().lock().unwrap().balance;

        assert_eq!(mateo_balance + netflix_balance, 200.0);
    }
}