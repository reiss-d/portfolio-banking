use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct User {
   pub id: Uuid,
   pub email: String,
   pub full_name: String,
   /// Password hashed using argon2.
   pub password_hash: String,
   pub created_at: DateTime<Utc>,
   pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Session {
   pub id: Uuid,
   /// The user this session belongs to.
   pub user_id: Uuid,
   /// SHA-256 hash of a random token. Original token is returned to the user in
   /// a cookie. Storing the hashed token means if this table is leaked, the
   /// token cannot be used to authenticate.
   pub token_hash: String,
   /// When the session expires.
   pub expires_at: DateTime<Utc>,
   pub created_at: DateTime<Utc>,
   /// When the session was last refreshed.
   pub updated_at: DateTime<Utc>,
}
