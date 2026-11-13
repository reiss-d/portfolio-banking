use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::CurrencyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
   /// A user owned account.
   User,
   /// The bank's own account for a single currency. It's involved in every
   /// payment into or out of the bank.
   Asset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Account {
   pub id: Uuid,
   pub kind: AccountKind,
   /// NULL for asset accounts. Users can have multiple accounts (no use cases currently).
   pub user_id: Option<Uuid>,
   /// Eight digit account number. Asset accounts are assigned a fixed number
   /// from the reserved range, user accounts take the next number from the sequence.
   pub account_number: String,
   /// The name of the account, for example "Current Account" or "GBP Asset Account".
   pub name: String,
   /// The currency stored, for example "GBP" or "USD".
   pub currency: CurrencyCode,
   /// For user accounts:
   ///   The money the user has in the bank. 100000 means the user has 1,000.00.
   ///   Currently can only be zero or positive.
   /// For asset accounts:
   ///   The bank's own money for this currency, received from outside the bank.
   ///   -100000 means the bank holds 1,000.00, it doesn't mean the bank owes anything.
   ///   Currently can only be zero or negative (overdrafts are not allowed).
   /// When a user is paid from outside the bank, their balance increases and the bank's asset
   /// balance decreases (the bank holds more money) and vice versa.
   /// Asset balances are stored as negative because journal entries must sum to zero. So if
   /// a user account gets +100000, the asset account gets -100000.
   pub balance: i64,
   /// Money reserved for outgoing transactions that are being screened or on hold.
   pub reserved_amount: i64,
   pub created_at: DateTime<Utc>,
}
