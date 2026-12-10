use chrono::{DateTime, Utc};
use derive_more::Display;
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;

use crate::{
   Amount, CurrencyCode, UserId, ValidationError,
   macros::{define_enum, define_id, define_text},
};

/// A user owned or asset bank account.
#[derive(Debug, Clone)]
pub struct Account {
   pub id: AccountId,
   /// The entity that owns the account.
   pub owner: AccountOwner,
   /// Eight digit account number. Asset accounts are assigned a fixed number
   /// from the reserved range, user accounts take the next number from the sequence.
   pub account_number: AccountNumber,
   /// The name of the account, for example "Current Account" or "GBP Asset Account".
   pub name: AccountName,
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
   pub balance: Amount,
   /// Money reserved for outgoing transactions that are being screened or on hold.
   pub reserved_amount: Amount,
   pub created_at: DateTime<Utc>,
}

impl Account {
   /// The kind of bank account.
   #[must_use]
   pub const fn kind(&self) -> AccountKind {
      return match self.owner {
         AccountOwner::User(_) => AccountKind::User,
         AccountOwner::Bank => AccountKind::Asset,
      };
   }
}

define_id! {
   /// A bank account's unique identifier.
   AccountId
}

define_enum!(
   "account_kind",
   /// The kind of bank account.
   pub enum AccountKind {
      /// A user owned account.
      User,
      /// The bank's own account for a single currency. It's involved in every
      /// payment into or out of the bank.
      Asset,
   }
);

/// The entity that owns the account.
///
/// This is used in place of the database enum [`AccountKind`] and its
/// nullable `user_id` column, to make illegal states unrepresentable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountOwner {
   /// Account owner is a user.
   User(UserId),
   /// Account owner is the bank (for asset accounts).
   Bank,
}

/// An eight digit account number.
#[derive(
   Debug, Display, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct AccountNumber(String);

impl AccountNumber {
   pub const NUM_DIGITS: usize = 8;

   #[must_use]
   pub fn as_str(&self) -> &str {
      return &self.0;
   }
}

impl TryFrom<String> for AccountNumber {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      let number = input.trim();

      if number.len() != Self::NUM_DIGITS {
         return Err(ValidationError::new(
            "An account number must be 8 digits long.",
         ));
      }
      if !number.bytes().all(|b| b.is_ascii_digit()) {
         return Err(ValidationError::new(
            "An account number must contain only digits.",
         ));
      }

      // Only reallocate if input was trimmed.
      let number =
         if number.len() == input.len() { input } else { number.to_owned() };

      return Ok(Self(number));
   }
}

impl TryFrom<&str> for AccountNumber {
   type Error = ValidationError;

   fn try_from(input: &str) -> Result<Self, Self::Error> {
      return Self::try_from(input.to_owned());
   }
}

impl AsRef<str> for AccountNumber {
   fn as_ref(&self) -> &str {
      return &self.0;
   }
}

define_text! {
   /// A bank account's name.
   AccountName { label: "Account name", max: 50 }
}

impl Default for AccountName {
   fn default() -> Self {
      return Self::try_from("Current")
         .expect("Current is a valid account name");
   }
}
