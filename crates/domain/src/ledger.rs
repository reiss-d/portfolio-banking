use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;

use crate::{AccountId, Amount, CurrencyCode, macros::define_id};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub struct JournalEntry {
   pub id: JournalEntryId,
   pub currency: CurrencyCode,
   /// Set if this entry reverses a previous entry.
   pub reverses_id: Option<JournalEntryId>,
   pub created_at: DateTime<Utc>,
}

define_id! {
   /// A journal entry's unique identifier.
   JournalEntryId
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub struct Posting {
   pub id: PostingId,
   /// The journal entry this posting belongs to.
   pub journal_entry_id: JournalEntryId,
   /// The account being credited or debited.
   pub account_id: AccountId,
   /// The amount being credited or debited. Positive is a credit, negative is a debit.
   pub amount: Amount,
}

define_id! {
   /// A posting's unique identifier.
   PostingId
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct JournalEntryWithPostings {
   pub entry: JournalEntry,
   pub postings: Vec<Posting>,
}
