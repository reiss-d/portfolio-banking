use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::CurrencyCode;

/// The kind of transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionKind {
   /// A transfer between two user accounts.
   Transfer,
   /// From/to outside the bank.
   External,
   /// A reversal of a previous transaction.
   Reversal,
}

/// The direction of a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionDirection {
   /// The money is moving out of the account.
   Outgoing,
   /// The money is moving into the account.
   Incoming,
}

/// The lifecycle of a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionStatus {
   /// Being screened for risk.
   Screening,
   /// Deemed risky and being held for user approval.
   OnHold,
   /// Was not deemed risky or has been approved.
   Posted,
   /// Was on hold but was rejected manually by a user.
   Declined,
}

/// Why a transaction was declined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclineReason {
   /// Rejected manually by a user while on hold.
   UserRejected,
   /// Hold ran out before user approval was received.
   Expired,
}

/// Different kinds of spending and income categories, e.g. Groceries or Salary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
   pub id: String,
   /// The name of the category shown to users.
   pub name: String,
   /// The category is dependent on the direction of the transaction.
   pub direction: TransactionDirection,
}

/// Well-known businesses that users spend money with, e.g. Amazon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Merchant {
   pub id: String,
   /// The name of the merchant shown to users.
   pub name: String,
   /// The default category to assign to a transaction with this merchant.
   pub category_id: String,
}

/// Stores a note assigned to a transfer between two user owned accounts. Both
/// sides of the transfer can read it, only the sender can write it.
///
/// Details of the transfer are included in the transactions that reference it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
   pub id: Uuid,
   /// Optional note from the sender, shown to both sides. Will be screened for
   /// risk.
   pub note: Option<String>,
   pub created_at: DateTime<Utc>,
}

/// The user facing record of a money movement on one of their accounts.
///
/// A transaction is created when a money movement is initiated and may be
/// held for risk screening, with its rows updated as it moves through its
/// lifecycle. If a transaction never posts, it's still kept, those that do post
/// can only be undone by creating a new reversal transaction.
///
/// Once a transaction posts, only then are they recorded in the ledger as a
/// journal entry and postings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
   pub id: Uuid,
   /// The account this transaction appears on. Always a user account.
   pub account_id: Uuid,
   /// The other side of the money movement. The bank asset account for
   /// external transactions.
   pub offset_account_id: Uuid,
   /// Whether money is leaving or arriving in `account_id`.
   pub direction: TransactionDirection,
   /// The kind of transaction. Determines which fields are required.
   pub kind: TransactionKind,
   /// Current stage of the transaction's lifecycle.
   pub status: TransactionStatus,
   /// The amount of money being moved. Always positive.
   pub amount: i64,
   /// The currency of the money being moved.
   pub currency: CurrencyCode,
   /// A key used to deduplicate requests, stopping retried requests from
   /// accidentally moving money twice. Set only on transactions that initiated
   /// a money movement e.g. cannot be set on the recipient's side of a transfer.
   pub idempotency_key: Option<Uuid>,
   /// The transfer this transaction is one side of. Used to read the note.
   /// Set if kind = 'transfer'.
   pub transfer_id: Option<Uuid>,
   /// Contains the unprocessed text an external transaction arrived with,
   /// e.g. `TST* AMAZON.COM *78923-NY`. Set if kind = 'external'.
   pub raw_description: Option<String>,
   /// The transaction this one reverses. Set if kind = 'reversal'.
   pub reverses_transaction_id: Option<Uuid>,
   /// The time the hold expires, after which the transaction is declined as
   /// expired. Set if status = 'on_hold'.
   pub hold_expires_at: Option<DateTime<Utc>>,
   /// The reason the transaction was declined. Set if status = 'declined'.
   pub decline_reason: Option<DeclineReason>,
   /// When the transaction was declined. Set if status = 'declined'.
   pub declined_at: Option<DateTime<Utc>>,
   /// The posting that recorded this transaction in the ledger.
   /// Set if status = 'posted'.
   pub posting_id: Option<Uuid>,
   /// When the transaction posted. Set if status = 'posted'.
   pub posted_at: Option<DateTime<Utc>>,
   /// The category the user manually set for this transaction, overriding
   /// the model's prediction.
   pub category_override_id: Option<String>,
   /// The merchant the user manually set for this transaction, overriding
   /// the model's prediction.
   pub merchant_override_id: Option<String>,
   /// When the transaction was created.
   pub created_at: DateTime<Utc>,
}
