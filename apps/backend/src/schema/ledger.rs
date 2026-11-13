use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::CurrencyCode;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct JournalEntry {
   pub id: Uuid,
   pub currency: CurrencyCode,
   /// Set if this entry reverses a previous entry.
   pub reverses_id: Option<Uuid>,
   pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Posting {
   pub id: Uuid,
   /// The journal entry this posting belongs to.
   pub journal_entry_id: Uuid,
   /// The account being credited or debited.
   pub account_id: Uuid,
   /// The amount being credited or debited. Positive is a credit, negative is a debit.
   pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct JournalEntryWithPostings {
   pub entry: JournalEntry,
   pub postings: Vec<Posting>,
}
