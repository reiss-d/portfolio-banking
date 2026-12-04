/// A newtype wrapper around a UUID.
///
/// # Example
///
/// ```ignore
/// define_id! {
///    /// A user's unique identifier.
///    UserId
/// }
/// ```
macro_rules! define_id {
   ($(#[$meta:meta])* $name:ident) => {
      $(#[$meta])*
      #[derive(
         Debug,
         Clone,
         Copy,
         PartialEq,
         Eq,
         PartialOrd,
         Ord,
         Hash,
         ::serde::Serialize,
         ::serde::Deserialize,
         ::sqlx::Type,
      )]
      #[serde(transparent)]
      #[sqlx(transparent)]
      pub struct $name(::uuid::Uuid);

      impl $name {
         #[must_use]
         pub const fn from_uuid(uuid: ::uuid::Uuid) -> Self {
            return Self(uuid);
         }

         #[must_use]
         pub const fn into_uuid(self) -> ::uuid::Uuid {
            return self.0;
         }
      }

      impl From<::uuid::Uuid> for $name {
         fn from(uuid: ::uuid::Uuid) -> Self {
            return Self(uuid);
         }
      }

      impl From<$name> for ::uuid::Uuid {
         fn from(id: $name) -> Self {
            return id.0;
         }
      }

      impl TryFrom<String> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: String) -> Result<Self, Self::Error> {
            return Self::try_from(input.as_str());
         }
      }

      impl TryFrom<&str> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: &str) -> Result<Self, Self::Error> {
            return ::uuid::Uuid::try_parse(input)
               .map(Self)
               .map_err(|e| crate::ValidationError::new(format!("Invalid {}: {e}", stringify!($name))));
         }
      }

      impl ::std::fmt::Display for $name {
         fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            return ::std::fmt::Display::fmt(&self.0, f);
         }
      }
   };
}

pub(crate) use define_id;

/// A newtype wrapper around a [`String`] used as a unique identifier.
///
/// # Example
///
/// ```ignore
/// define_string_id! {
///    /// A category's unique identifier.
///    CategoryId
/// }
/// ```
macro_rules! define_string_id {
   ($(#[$meta:meta])* $name:ident) => {
      $(#[$meta])*
      #[derive(
         Debug,
         Clone,
         PartialEq,
         Eq,
         PartialOrd,
         Ord,
         Hash,
         ::serde::Serialize,
         ::serde::Deserialize,
         ::sqlx::Type,
      )]
      #[serde(transparent)]
      #[sqlx(transparent)]
      pub struct $name(String);

      impl $name {
         #[must_use]
         pub fn as_str(&self) -> &str {
            return &self.0;
         }
      }

      impl From<$name> for String {
         fn from(id: $name) -> Self {
            return id.0;
         }
      }

      impl TryFrom<String> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: String) -> Result<Self, Self::Error> {
            if input.is_empty() {
               return Err(crate::ValidationError::new(
                  concat!(stringify!($name), " can't be empty."),
               ));
            }
            if input.to_lowercase() != input {
               return Err(crate::ValidationError::new(
                  concat!(stringify!($name), " must be in lowercase."),
               ));
            }
            if input.contains(char::is_whitespace) {
               return Err(crate::ValidationError::new(
                  concat!(stringify!($name), " can't contain whitespace."),
               ));
            }
            return Ok(Self(input));
         }
      }

      impl TryFrom<&str> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: &str) -> Result<Self, Self::Error> {
            return Self::try_from(input.to_owned());
         }
      }

      impl AsRef<str> for $name {
         fn as_ref(&self) -> &str {
            return &self.0;
         }
      }

      impl ::std::fmt::Display for $name {
         fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            return ::std::fmt::Display::fmt(&self.0, f);
         }
      }
   };
}

pub(crate) use define_string_id;

/// A newtype wrapper around a [`String`] that trims its input and checks that
/// it's not empty and not longer than `max`.
///
/// # Example
///
/// ```ignore
/// define_text! {
///    /// A user's full name.
///    FullName { label: "Full name",  max: 100 }
/// }
/// ```
macro_rules! define_text {
   (
      $(#[$meta:meta])*
      $name:ident {
         label: $label:literal,
         max: $max:expr $(,)?
      }
   ) => {
      $(#[$meta])*
      #[derive(
         Debug,
         Clone,
         PartialEq,
         Eq,
         Hash,
         ::serde::Serialize,
         ::serde::Deserialize,
         ::sqlx::Type,
      )]
      #[serde(transparent)]
      #[sqlx(transparent)]
      pub struct $name(String);

      impl $name {
         pub const MAX_LENGTH: usize = $max;

         #[must_use]
         pub fn as_str(&self) -> &str {
            return &self.0;
         }
      }

      impl TryFrom<String> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: String) -> Result<Self, Self::Error> {
            let text = input.trim();

            if text.is_empty() {
               return Err(crate::ValidationError::new(
                  concat!($label, " can't be empty."),
               ));
            }

            if text.chars().count() > Self::MAX_LENGTH {
               return Err(crate::ValidationError::new(format!(
                  concat!($label, " can't be longer than {} characters."),
                  Self::MAX_LENGTH,
               )));
            }

            // Only reallocate if input was trimmed.
            let text =
               if text.len() == input.len() { input } else { text.to_owned() };

            return Ok(Self(text));
         }
      }

      impl TryFrom<&str> for $name {
         type Error = crate::ValidationError;

         fn try_from(input: &str) -> Result<Self, Self::Error> {
            return Self::try_from(input.to_owned());
         }
      }

      impl AsRef<str> for $name {
         fn as_ref(&self) -> &str {
            return &self.0;
         }
      }

      impl ::std::fmt::Display for $name {
         fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            return ::std::fmt::Display::fmt(&self.0, f);
         }
      }
   };
}

pub(crate) use define_text;

/// Defines an enum that maps to the Postgres enum type `$type_name`.
///
/// # Example
///
/// ```ignore
/// define_enum!(
///    "account_kind",
///    /// The kind of bank account.
///    pub enum AccountKind {
///       /// A user owned account.
///       User,
///       /// The bank's own account for a single currency.
///       Asset,
///    }
/// );
/// ```
macro_rules! define_enum {
   (
      $type_name:literal,
      $(#[$meta:meta])*
      $vis:vis enum $name:ident {
         $(
            $(#[$variant_meta:meta])*
            $variant:ident
         ),+ $(,)?
      }
   ) => {
      $(#[$meta])*
      #[derive(
         Debug,
         ::derive_more::Display,
         Clone,
         Copy,
         PartialEq,
         Eq,
         Hash,
         ::serde::Serialize,
         ::serde::Deserialize,
         ::sqlx::Type,
      )]
      #[sqlx(type_name = $type_name, rename_all = "snake_case")]
      #[serde(rename_all = "snake_case")]
      #[display(rename_all = "snake_case")]
      $vis enum $name {
         $(
            $(#[$variant_meta])*
            $variant,
         )+
      }
   };
}

pub(crate) use define_enum;
