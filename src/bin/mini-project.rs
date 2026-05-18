use std::collections::HashMap;

// Enum to handle different types of ledger activities 
enum Transaction {
    Deposit { account: String, amount: i32 },
    Withdraw { account: String, amount: i32 },
    Transfer { from: String, to: String, amount: i32 },
}

struct Ledger {
    accounts: HashMap<String, i32>, 
    history: Vec<Transaction>,      
}

// call methods on our struct
impl Ledger {
    fn get_balance(&self, account_name: &str) -> i32 {
        match self.accounts.get(account_name) {
            Some(&balance) => balance,
            None => 0, // Default to 0 if account isn't found 
        }
    }

    fn apply_transaction(&mut self, tx: Transaction) {
    match tx {
        Transaction::Deposit { account, amount } => {
            let balance = self.accounts.entry(account).or_insert(0); 
            *balance += amount; // Dereference to update the value 
        },
        Transaction::Transfer { from, to, amount } => {
            // Logic to move funds between two HashMap entries
            if self.get_balance(&from) >= amount {
                *self.accounts.get_mut(&from).unwrap() -= amount;
                *self.accounts.entry(to).or_insert(0) += amount;
            }
        },
        _ => (), // Handle other cases or ignored variants 
    }
}
}



fn main(){
    println!("Mini project")
}