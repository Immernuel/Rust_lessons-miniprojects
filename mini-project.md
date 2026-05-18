1. Data Structures
   To manage the ledger, we use a HashMap for efficient account lookups and a Transaction enum to represent different types of financial activity.

- Accounts: A HashMap<String, i32> maps account names (keys) to their respective balances (values)
- Transactions: An Enum is the best way to define different variants of ledger entries, allowing us to store specific data for each type
-
