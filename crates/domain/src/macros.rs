/// A newtype wrapper around a UUID.
macro_rules! define_id {
   ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {$(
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
   )+};
}

pub(crate) use define_id;
