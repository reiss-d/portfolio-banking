use std::fmt::{self, Debug, Display};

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

   // This should never panic since we know these account numbers are valid.
   #[allow(clippy::missing_panics_doc)]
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
