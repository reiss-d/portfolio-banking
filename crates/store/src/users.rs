//! Users and the details they sign in with.

use domain::{Email, FullName, Moment, User, UserCredentials, UserId};
use sqlx::{PgExecutor, PgTransaction};

use crate::DatabaseErrorExt;

#[derive(Debug, thiserror::Error)]
pub enum CreateUserError {
   #[error("This email address is taken.")]
   EmailTaken,
   #[error(transparent)]
   Database(#[from] sqlx::Error),
}

/// Creates a new user.
pub async fn create<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   email: &Email,
   full_name: &FullName,
   password_hash: &str,
) -> Result<User, CreateUserError> {
   let id: UserId = at.new_id();
   sqlx::query!(
      "INSERT INTO users (id, email, full_name, password_hash, created_at, updated_at)
       VALUES ($1, $2, $3, $4, $5, $6)",
      id as _,
      email as _,
      full_name as _,
      password_hash,
      at.time,
      at.time,
   )
   .execute(db)
   .await
   .map_err(|error| {
      if error.is_unique_violation() {
         return CreateUserError::EmailTaken;
      }
      return CreateUserError::Database(error);
   })?;

   return Ok(User {
      id,
      email: email.clone(),
      full_name: full_name.clone(),
   });
}

/// Checks if a user with the given email exists.
pub async fn exists<'c>(
   db: impl PgExecutor<'c>,
   email: &Email,
) -> sqlx::Result<bool> {
   return sqlx::query_scalar!(
      r#"SELECT EXISTS (SELECT 1 FROM users WHERE email = $1) AS "exists!""#,
      email as _,
   )
   .fetch_one(db)
   .await;
}

/// Selects a user by email and returns their credentials.
pub async fn credentials<'c>(
   db: impl PgExecutor<'c>,
   email: &Email,
) -> sqlx::Result<Option<UserCredentials>> {
   let row = sqlx::query!(
      r#"SELECT id AS "id: UserId", email AS "email: Email",
                full_name AS "full_name: FullName", password_hash
         FROM users
         WHERE email = $1"#,
      email as _,
   )
   .fetch_optional(db)
   .await?;

   return Ok(row.map(|row| UserCredentials {
      user: User {
         id: row.id,
         email: row.email,
         full_name: row.full_name,
      },
      password_hash: row.password_hash,
   }));
}
