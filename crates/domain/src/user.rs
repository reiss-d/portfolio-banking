use std::{
   fmt::{self, Debug},
   sync::LazyLock,
};

use chrono::{DateTime, Utc};
use derive_more::Display;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sqlx::prelude::{FromRow, Type};

use crate::{
   ValidationError,
   macros::{define_id, define_text},
};

/// A user of the bank.
#[derive(Debug, Clone, FromRow)]
pub struct User {
   pub id: UserId,
   pub email: Email,
   pub full_name: FullName,
}

define_id! {
   /// A user's unique identifier.
   UserId
}

/// A user's email address.
#[derive(
   Debug, Display, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct Email(String);

impl Email {
   pub const MAX_LENGTH: usize = 320;

   #[must_use]
   pub fn as_str(&self) -> &str {
      return &self.0;
   }
}

impl TryFrom<String> for Email {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      return Self::try_from(input.as_str());
   }
}

impl TryFrom<&str> for Email {
   type Error = ValidationError;

   fn try_from(input: &str) -> Result<Self, Self::Error> {
      static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
         Regex::new(r"^[^@\s]+@[^@\s]+$").expect("valid email regex")
      });

      let email = input.trim().to_lowercase();

      if email.len() > Self::MAX_LENGTH {
         return Err(ValidationError::new("Email address is too long."));
      }
      if !EMAIL_RE.is_match(&email) {
         return Err(ValidationError::new("Invalid email address."));
      }
      return Ok(Self(email));
   }
}

impl AsRef<str> for Email {
   fn as_ref(&self) -> &str {
      return &self.0;
   }
}

define_text! {
   /// A user's full name.
   FullName { label: "Full name", max: 100 }
}

/// A user's password.
#[derive(Clone)]
pub struct Password(String);

impl Password {
   pub const MIN_LENGTH: usize = 8;
   pub const MAX_LENGTH: usize = 100;

   // This should be the only method that exposes the password.
   // DO NOT implement `AsRef<str>`.
   #[must_use]
   pub fn expose(&self) -> &str {
      return &self.0;
   }
}

impl TryFrom<String> for Password {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      let len = input.chars().count();

      // TODO(feat): Require strong password.

      if !(Self::MIN_LENGTH..=Self::MAX_LENGTH).contains(&len) {
         return Err(ValidationError::new(format!(
            "Password must be between {} and {} characters.",
            Self::MIN_LENGTH,
            Self::MAX_LENGTH,
         )));
      }

      return Ok(Self(input));
   }
}

impl TryFrom<&str> for Password {
   type Error = ValidationError;

   fn try_from(input: &str) -> Result<Self, Self::Error> {
      return Self::try_from(input.to_owned());
   }
}

impl Debug for Password {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      return f.write_str("Password(<REDACTED>)");
   }
}

/// A user with their password hash.
#[derive(Debug, Clone, FromRow)]
pub struct UserCredentials {
   #[sqlx(flatten)]
   pub user: User,
   pub password_hash: String,
}

/// A user's session.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
   /// The un-hashed session token.
   pub token: String,
   /// When the session expires.
   pub expires_at: DateTime<Utc>,
}

/// Redacts the un-hashed session token for logging.
impl Debug for Session {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      return f
         .debug_struct("Session")
         .field("token", &"<REDACTED>")
         .field("expires_at", &self.expires_at)
         .finish();
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn emails_are_normalised() {
      let email = Email::try_from("  Alice@Example.COM ").expect("valid");
      assert_eq!(email.as_str(), "alice@example.com");
      assert!(Email::try_from("alice").is_err());
      assert!(Email::try_from("@example.com").is_err());
   }

   #[test]
   fn full_names_are_trimmed_and_bounded() {
      let name =
         FullName::try_from("  Alice Smith ".to_owned()).expect("valid");
      assert_eq!(name.as_str(), "Alice Smith");
      assert!(FullName::try_from("   ".to_owned()).is_err());
      assert!(FullName::try_from("a".repeat(101)).is_err());
      assert!(FullName::try_from("a".repeat(100)).is_ok());
   }

   #[test]
   fn passwords_are_redacted() {
      let password =
         Password::try_from("some password".to_owned()).expect("valid");
      assert_eq!(format!("{password:?}"), "Password(<REDACTED>)");
      assert!(Password::try_from("short".to_owned()).is_err());
   }
}
