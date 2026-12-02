use thiserror::Error;

/// An error that occurs when validating input.
#[derive(Debug, Clone, Error)]
#[error("{0}")]
pub struct ValidationError(String);

impl ValidationError {
   pub fn new(message: impl Into<String>) -> Self {
      return Self(message.into());
   }
}
