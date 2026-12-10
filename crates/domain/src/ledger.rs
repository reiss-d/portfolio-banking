use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;
use std::collections::HashSet;

use crate::{AccountId, Amount, CurrencyCode, macros::define_id};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub struct JournalEntryRow {
   pub id: JournalEntryId,
   /// The kind of currency being moved.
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
pub struct PostingRow {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum JournalEntryError {
   #[error("A posting cannot have an amount of zero.")]
   ZeroPostingAmount,
   #[error("A journal entry must have at least two postings.")]
   TooFewPostings,
   #[error("A journal entry must sum to zero.")]
   Unbalanced,
   #[error("The amounts in this journal entry are too large.")]
   Overflow,
   #[error("A journal entry cannot have a posting with the same account.")]
   DuplicateAccount,
}

/// A balanced movement of money between accounts.
//  IMPORTANT: Fields are private to enforce immutability outside of this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
   currency: CurrencyCode,
   postings: Vec<Posting>,
}

impl JournalEntry {
   pub fn new(
      currency: CurrencyCode,
      postings: Vec<Posting>,
   ) -> Result<Self, JournalEntryError> {
      if postings.len() < 2 {
         return Err(JournalEntryError::TooFewPostings);
      }

      // Ensure the entry is balanced.
      let total = Amount::checked_sum(postings.iter().map(|p| p.amount))
         .ok_or(JournalEntryError::Overflow)?;
      if total != Amount::ZERO {
         return Err(JournalEntryError::Unbalanced);
      }

      // Ensure the amounts are negatable otherwise attempting to reverse the
      // entry will result in an overflow.
      if postings
         .iter()
         .any(|p| p.amount.checked_neg().is_none())
      {
         return Err(JournalEntryError::Overflow);
      }

      // Ensure the postings don't have the same account.
      let accounts = postings
         .iter()
         .map(|p| p.account)
         .collect::<HashSet<_>>();
      if accounts.len() != postings.len() {
         return Err(JournalEntryError::DuplicateAccount);
      }

      return Ok(Self { currency, postings });
   }

   /// Returns a new journal entry that is the reverse of this one.
   #[must_use]
   pub fn reversed(&self) -> Self {
      return Self {
         currency: self.currency,
         postings: self
            .postings
            .iter()
            .map(|p| Posting { account: p.account, amount: -p.amount })
            .collect(),
      };
   }

   /// The kind of currency being moved.
   pub const fn currency(&self) -> CurrencyCode {
      return self.currency;
   }

   /// The postings that make up the journal entry.
   pub fn postings(&self) -> &[Posting] {
      return &self.postings;
   }
}

/// One debit or credit line of a journal entry.
//  IMPORTANT: Fields are private to enforce immutability outside of this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
   /// The account being credited or debited.
   account: AccountId,
   /// The amount being credited or debited. Positive is a credit, negative is a debit.
   amount: Amount,
}

impl Posting {
   pub const fn new(
      account: AccountId,
      amount: Amount,
   ) -> Result<Self, JournalEntryError> {
      if amount.is_zero() {
         return Err(JournalEntryError::ZeroPostingAmount);
      }
      return Ok(Self { account, amount });
   }

   /// The account being credited or debited.
   pub const fn account(&self) -> &AccountId {
      return &self.account;
   }

   /// The amount being credited or debited. Positive is a credit, negative is a debit.
   pub const fn amount(&self) -> &Amount {
      return &self.amount;
   }
}

#[cfg(test)]
mod tests {
   use uuid::Uuid;

   use super::*;

   fn entry(
      postings: Vec<(u128, i64)>,
   ) -> Result<JournalEntry, JournalEntryError> {
      let posts = postings
         .into_iter()
         .map(|(id, amount)| {
            Posting::new(
               AccountId::from_uuid(Uuid::from_u128(id)),
               Amount::from_minor(amount),
            )
         })
         .collect::<Result<Vec<Posting>, JournalEntryError>>()?;

      return JournalEntry::new(CurrencyCode::GBP, posts);
   }

   #[test]
   fn valid_entries() -> Result<(), JournalEntryError> {
      entry(vec![(1, 100), (2, -100)])?;
      entry(vec![(1, 100_000_000), (2, -100_000_000)])?;
      entry(vec![(1, 10), (2, 20), (3, -30)])?;
      entry(vec![(1, 10), (2, -15), (3, 20), (4, -15)])?;

      return Ok(());
   }

   #[test]
   fn invalid_entries() {
      assert_eq!(
         entry(vec![(1, -100)]),
         Err(JournalEntryError::TooFewPostings)
      );
      assert_eq!(
         entry(vec![(1, 0), (2, 0)]),
         Err(JournalEntryError::ZeroPostingAmount)
      );
      assert_eq!(
         entry(vec![(1, -100), (2, 99)]),
         Err(JournalEntryError::Unbalanced)
      );
      assert_eq!(
         entry(vec![(1, i64::MAX), (2, i64::MAX)]),
         Err(JournalEntryError::Overflow)
      );
      assert_eq!(
         entry(vec![
            (1, i64::MAX / 2),
            (2, i64::MAX / 2),
            (3, 2),
            (4, (i64::MIN))
         ]),
         Err(JournalEntryError::Overflow)
      );
      assert_eq!(
         entry(vec![(1, -100), (1, 100)]),
         Err(JournalEntryError::DuplicateAccount)
      );
   }
}
