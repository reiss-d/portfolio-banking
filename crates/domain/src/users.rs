use std::{
   fmt::{self, Debug},
   sync::LazyLock,
};

use derive_more::Display;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;
use uuid::Uuid;

use crate::ValidationError;

/// A user of the bank.
#[derive(Debug, Clone)]
pub struct User {
   pub id: UserId,
   pub email: Email,
   pub full_name: FullName,
}

/// A user's unique id.
#[derive(
   Debug,
   Display,
   Clone,
   Copy,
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
pub struct UserId(Uuid);

impl UserId {
   pub const fn from_uuid(uuid: Uuid) -> Self {
      return Self(uuid);
   }

   pub const fn into_uuid(self) -> Uuid {
      return self.0;
   }
}

impl From<Uuid> for UserId {
   fn from(uuid: Uuid) -> Self {
      return Self(uuid);
   }
}

impl From<UserId> for Uuid {
   fn from(id: UserId) -> Self {
      return id.0;
   }
}

impl TryFrom<String> for UserId {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      return Self::try_from(input.as_str());
   }
}

impl TryFrom<&str> for UserId {
   type Error = ValidationError;

   fn try_from(input: &str) -> Result<Self, Self::Error> {
      return Uuid::try_parse(input)
         .map(Self)
         .map_err(|e| ValidationError::new(format!("Invalid user ID: {e}")));
   }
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

/// A user's full name.
#[derive(
   Debug, Display, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct FullName(String);

impl FullName {
   pub const MAX_LENGTH: usize = 100;

   pub fn as_str(&self) -> &str {
      return &self.0;
   }

   pub fn into_string(self) -> String {
      return self.0;
   }
}

impl TryFrom<String> for FullName {
   type Error = ValidationError;

   fn try_from(input: String) -> Result<Self, Self::Error> {
      let name = input.trim();

      if name.is_empty() {
         return Err(ValidationError::new("Full name can't be empty."));
      }

      if name.chars().count() > Self::MAX_LENGTH {
         return Err(ValidationError::new(format!(
            "Full name can't be longer than {} characters.",
            Self::MAX_LENGTH,
         )));
      }

      // Only reallocate if input was trimmed.
      let text =
         if name.len() == input.len() { input } else { name.to_owned() };

      return Ok(Self(text));
   }
}

impl AsRef<str> for FullName {
   fn as_ref(&self) -> &str {
      return &self.0;
   }
}

/// A user's password.
#[derive(Clone)]
pub struct Password(String);

impl Password {
   pub const MIN_LENGTH: usize = 8;
   pub const MAX_LENGTH: usize = 100;

   // This should be the only method that exposes the password.
   // DO NOT implement `AsRef<str>`.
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
   fn passwords_are_redacted() {
      let password =
         Password::try_from("some password".to_owned()).expect("valid");
      assert_eq!(format!("{password:?}"), "Password(<redacted>)");
      assert!(Password::try_from("short".to_owned()).is_err());
   }
}
