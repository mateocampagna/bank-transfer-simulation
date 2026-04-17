use crate::bank::account::{self, Account, AccountError};
use std::sync::{Arc, Mutex};

enum TransferStatus{
    Pending,
    Success,
    Failed,
}   
#[derive(Debug)]
pub enum TransferError{
    LockError,
    AccountError(AccountError),
}

impl From<AccountError> for TransferError{
    fn from(a:AccountError) -> TransferError{
        TransferError::AccountError(a)
    }
}
pub struct Transfer {
    pub from_account:Arc<Mutex<Account>>, 
    pub to_account:Arc<Mutex<Account>>,
    pub status:TransferStatus,
    pub amount:f64,
    pub transaction_id:u64,
}   

impl Transfer{
    pub fn new(transaction_id:u64, from_account:Arc<Mutex<Account>>, to_account:Arc<Mutex<Account>>, amount:f64) -> Result<Transfer, TransferError>{
        if amount <= 0.0 {
            return Err(TransferError::AccountError(AccountError::InvalidAmount));
        }
        Ok(Transfer { 
            from_account,
            to_account,
            status:TransferStatus::Pending,
            amount,
            transaction_id
        })
    }

    // general case (accouunt to account, not only service to account)
    pub fn execute(&mut self) -> Result<String, TransferError>{
            let from_id = self.from_account.lock().map_err(|_| TransferError::LockError)?.id;

            let (first, second) = {
            let to_id = self.to_account.lock().map_err(|_| TransferError::LockError)?.id;
            // stategy to resolve the priority: lower id first
            // f => from or to
            // s => to or from
            if from_id < to_id {
                (Arc::clone(&self.from_account), Arc::clone(&self.to_account))
            }
            else{
                (Arc::clone(&self.to_account), Arc::clone(&self.from_account))
            }
        };

        let mut first_lock = first.lock().map_err(|_| TransferError::LockError)?;
        let mut second_lock = second.lock().map_err(|_| TransferError::LockError)?;

        // identify from and to 
        let (from_lock, to_lock) = {
            if first_lock.id == from_id {
                (&mut *first_lock, &mut *second_lock)
            }
            else {
                (&mut *second_lock, &mut *first_lock)
            }
        };
        // automatic debitation from the account / service -> from substract to 
        to_lock.debit(self.amount)?;
        from_lock.credit(self.amount)?;

        // change status
        self.status = TransferStatus::Success;

         Ok(format!(
            "[TX #{}] | From: {} -> To: {} | Amount: ${:.2} | Status: SUCCESS",
            self.transaction_id,
            from_lock.id,
            to_lock.id,
            self.amount,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::account::Account;
    use std::sync::{Arc, Mutex};

    fn make_account(name: String, id: u64, balance: f64) -> Arc<Mutex<Account>> {
        Arc::new(Mutex::new(Account::new(name, id, balance)))
    }

    #[test]
    fn transfer_moves_funds_correctly() {
        let netflix = make_account("Netflix".to_string(), 1, 0.0);
        let mateo = make_account("Mateo".to_string(), 2, 100.0);

        // netflix (from) le cobra a mateo (to)
        let mut tx = Transfer::new(1, Arc::clone(&netflix), Arc::clone(&mateo), 15.99).unwrap();
        tx.execute().unwrap();

        assert_eq!(netflix.lock().unwrap().balance, 15.99); // netflix recibio
        assert_eq!(mateo.lock().unwrap().balance, 84.01);   // mateo pago
    }

    #[test]
    fn transfer_new_rejects_zero_amount() {
        let alice = make_account("Mateo".to_string(), 1, 100.0);
        let netflix = make_account("Crunchyroll".to_string(), 2, 0.0);

        let result = Transfer::new(1, Arc::clone(&alice), Arc::clone(&netflix), 0.0);
        assert!(matches!(result, Err(TransferError::AccountError(_))));
    }

    #[test]
    fn transfer_new_rejects_negative_amount() {
        let alice = make_account("Mateo".to_string(), 1, 100.0);
        let netflix = make_account("Proton".to_string(), 2, 0.0);

        let result = Transfer::new(1, Arc::clone(&alice), Arc::clone(&netflix), -5.0);
        assert!(matches!(result, Err(TransferError::AccountError(_))));
    }
        
    #[test]
    fn concurrent_transfers_consistent_balance() {
        let service = make_account("Service".to_string(), 1, 0.0);
        let mateo = make_account("Mateo".to_string(), 2, 200.0);

        // 10 threads cobran $10 cada uno a mateo
        let handles: Vec<_> = (0..10).map(|i| {
            let from = Arc::clone(&service);
            let to = Arc::clone(&mateo);
            std::thread::spawn(move || {
                let mut tx = Transfer::new(i, from, to, 10.0).unwrap();
                tx.execute().ok();
            })
        }).collect();

        for h in handles { h.join().unwrap(); }

        let service_balance = service.lock().unwrap().balance;
        let mateo_balance = mateo.lock().unwrap().balance;

        assert_eq!(service_balance, 100.0);
        assert_eq!(mateo_balance, 100.0);
        assert_eq!(service_balance + mateo_balance, 200.0);
    }    
    #[test]
    fn transfer_fails_insufficient_funds() {
        let service = make_account("Netflix".to_string(), 1, 0.0);
        let mateo = make_account("Mateo".to_string(), 2, 10.0);

        // netflix intenta cobrarle 50 a mateo que solo tiene 10
        let mut tx = Transfer::new(1, Arc::clone(&service), Arc::clone(&mateo), 50.0).unwrap();
        let result = tx.execute();

        assert!(matches!(result, Err(TransferError::AccountError(_))));
        // ningun balance se modifico
        assert_eq!(service.lock().unwrap().balance, 0.0);
        assert_eq!(mateo.lock().unwrap().balance, 10.0);
    }
}