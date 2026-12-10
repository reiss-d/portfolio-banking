use std::{
   fmt::{self, Debug, Display},
   ops::Neg,
};

use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;

use crate::{AccountNumber, ValidationError};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[sqlx(type_name = "currency_code")]
#[allow(clippy::upper_case_acronyms)]
pub enum CurrencyCode {
   /// British Pound Sterling.
   GBP,
   /// Euro.
   EUR,
   /// United States Dollar.
   USD,
}

impl CurrencyCode {
   #[must_use]
   pub const fn as_str(&self) -> &str {
      return match self {
         Self::GBP => "GBP",
         Self::EUR => "EUR",
         Self::USD => "USD",
      };
   }

   #[allow(
      clippy::missing_panics_doc,
      reason = "we know these account numbers are valid"
   )]
   #[must_use]
   pub fn asset_account_number(&self) -> AccountNumber {
      let account = match self {
         Self::GBP => "00000001",
         Self::EUR => "00000002",
         Self::USD => "00000003",
      }
      .to_owned();

      // TODO(perf): Skip validation for known account numbers.
      return AccountNumber::try_from(account)
         .expect("valid known account number");
   }
}

impl TryFrom<String> for CurrencyCode {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      return Self::try_from(input.as_str());
   }
}

impl TryFrom<&str> for CurrencyCode {
   type Error = ValidationError;

   fn try_from(input: &str) -> Result<Self, Self::Error> {
      return match input {
         "GBP" => Ok(Self::GBP),
         "EUR" => Ok(Self::EUR),
         "USD" => Ok(Self::USD),
         _ => Err(ValidationError::new("Invalid currency code.")),
      };
   }
}

impl AsRef<str> for CurrencyCode {
   fn as_ref(&self) -> &str {
      return self.as_str();
   }
}

impl Debug for CurrencyCode {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      return f.write_str(self.as_str());
   }
}

impl Display for CurrencyCode {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      return f.write_str(self.as_str());
   }
}

/// A currency amount in minor units.
///
/// Required to ensure all arithmetic operations are safe, e.g. cannot overflow.
#[derive(
   Debug,
   Clone,
   Copy,
   Default,
   PartialEq,
   Eq,
   PartialOrd,
   Ord,
   Hash,
   Serialize,
   Deserialize,
   Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct Amount(i64);

impl Amount {
   pub const MIN: Self = Self(i64::MIN);
   pub const MAX: Self = Self(i64::MAX);
   pub const ZERO: Self = Self(0);

   pub const fn from_minor(minor: i64) -> Self {
      return Self(minor);
   }

   pub const fn as_minor(&self) -> i64 {
      return self.0;
   }

   #[must_use]
   pub const fn checked_add(self, other: Self) -> Option<Self> {
      return match self.0.checked_add(other.0) {
         Some(sum) => Some(Self(sum)),
         None => None,
      };
   }

   #[must_use]
   pub const fn checked_sub(self, other: Self) -> Option<Self> {
      return match self.0.checked_sub(other.0) {
         Some(difference) => Some(Self(difference)),
         None => None,
      };
   }

   #[must_use]
   pub const fn checked_neg(self) -> Option<Self> {
      return match self.0.checked_neg() {
         Some(negated) => Some(Self(negated)),
         None => None,
      };
   }

   #[must_use]
   pub fn checked_sum(amounts: impl IntoIterator<Item = Self>) -> Option<Self> {
      return amounts
         .into_iter()
         .try_fold(Self::ZERO, Self::checked_add);
   }

   /// Returns `true` if the amount is positive.
   ///
   /// This method is consistent with `i64::is_positive` which returns `false`
   /// for zero.
   pub const fn is_positive(self) -> bool {
      return self.0 > 0;
   }

   /// Returns `true` if the amount is zero.
   pub const fn is_zero(self) -> bool {
      return self.0 == 0;
   }
}

/// NOTE: This panics on `i64::MIN` and for this project it can be ignored
/// since values will never reach the limits of `i64`.
impl Neg for Amount {
   type Output = Self;

   fn neg(self) -> Self {
      return Self(-self.0);
   }
}

/// Displays as major units with two decimals, e.g. `12.34`.
// TODO(feat): if more currencies with different units were supported, this
// would need to be updated.
impl Display for Amount {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      let sign = if self.0 < 0 { "-" } else { "" };
      let minor = self.0.unsigned_abs();
      let major = minor / 100;
      let remainder = minor % 100;
      return write!(f, "{sign}{major}.{remainder:02}");
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn amounts_display_in_major_units() {
      assert_eq!(Amount::from_minor(123_456).to_string(), "1234.56");
      assert_eq!(Amount::from_minor(-5).to_string(), "-0.05");
   }
}
