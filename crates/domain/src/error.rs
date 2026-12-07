use sqlx::error::DatabaseError;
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

pub trait DatabaseErrorExt {
   /// Whether the error is a violation of a unique/primary key constraint.
   fn is_unique_violation(&self) -> bool;

   /// Whether the error is a violation of a check.
   fn is_check_violation(&self) -> bool;

   /// Whether the error is a violation of a foreign key.
   fn is_foreign_key_violation(&self) -> bool;
}

impl DatabaseErrorExt for sqlx::Error {
   fn is_unique_violation(&self) -> bool {
      return self
         .as_database_error()
         .is_some_and(DatabaseError::is_unique_violation);
   }

   fn is_check_violation(&self) -> bool {
      return self
         .as_database_error()
         .is_some_and(DatabaseError::is_check_violation);
   }

   fn is_foreign_key_violation(&self) -> bool {
      return self
         .as_database_error()
         .is_some_and(DatabaseError::is_foreign_key_violation);
   }
}
