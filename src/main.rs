mod bank;

use bank::account::Account;
use bank::bank::Bank;

fn main() {
    let mut bank = Bank::new("Rust National Bank");

    let mateo_id       = bank.add_account(Account::new("Mateo".to_string(), 1, 1000.0)).unwrap();
    let netflix_id     = bank.add_account(Account::new("Netflix".to_string(), 2, 0.0)).unwrap();
    let youtube_id     = bank.add_account(Account::new("YouTube Premium".to_string(), 3, 0.0)).unwrap();
    let crunchyroll_id = bank.add_account(Account::new("Crunchyroll".to_string(), 4, 0.0)).unwrap();

    bank.print_balances();

    let subscriptions = vec![
        (netflix_id,     mateo_id, 15.99, 1),
        (youtube_id,     mateo_id, 13.99, 2),
        (crunchyroll_id, mateo_id,  6.99, 3),
    ];

    println!("--- Processing subscriptions ---\n");

    for (from, to, amount, tx_id) in subscriptions {
        match bank.transfer(from, to, amount, tx_id) {
            Ok(msg) => println!("{}", msg),
            Err(e)  => println!("Transfer failed: {:?}", e),
        }
    }

    bank.print_balances();
}