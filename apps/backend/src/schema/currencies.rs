use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::upper_case_acronyms)]
pub enum CurrencyCode {
   /// British Pound Sterling.
   GBP,
   /// Euro.
   EUR,
   /// United States Dollar.
   USD,
}
