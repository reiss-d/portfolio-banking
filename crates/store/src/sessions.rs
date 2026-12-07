use chrono::{DateTime, TimeDelta, Utc};
use domain::{Email, FullName, Moment, User, UserId};
use sqlx::PgExecutor;
use uuid::Uuid;

/// Creates a new session for the given user and returns the expiry time.
pub async fn create<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   token_hash: &str,
   user: UserId,
   duration: TimeDelta,
) -> sqlx::Result<DateTime<Utc>> {
   // TODO(refactor): Do we require a dedicated session ID type, probably not?
   let id: Uuid = at.new_id();
   let now = at.time;
   let expires_at = now + duration;

   return sqlx::query!(
      "INSERT INTO sessions (id, token_hash, user_id, expires_at, created_at, updated_at)
       VALUES ($1, $2, $3, $4, $5, $6)",
      id as _,
      token_hash,
      user as _,
      expires_at,
      now,
      now,
   )
   .execute(db)
   .await
   .map(|_| expires_at);
}

/// Deletes a session using its token hash.
pub async fn delete<'c>(
   db: impl PgExecutor<'c>,
   token_hash: &str,
) -> sqlx::Result<()> {
   return sqlx::query!(
      "DELETE FROM sessions WHERE token_hash = $1",
      token_hash
   )
   .execute(db)
   .await
   .map(|_| ());
}

/// Selects the user a session belongs to (if it hasn't expired).
pub async fn user<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   token_hash: &str,
) -> sqlx::Result<Option<User>> {
   let now = at.time;

   return sqlx::query_as!(
      User,
      r#"SELECT u.id AS "id: UserId", u.email AS "email: Email",
                u.full_name AS "full_name: FullName"
         FROM sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = $1 AND s.expires_at > $2"#,
      token_hash,
      now,
   )
   .fetch_optional(db)
   .await;
}

/// Refreshes a session's expiry time (if it hasn't expired) and returns the
/// new expiry time.
pub async fn refresh<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   token_hash: &str,
   duration: TimeDelta,
) -> sqlx::Result<DateTime<Utc>> {
   let now = at.time;
   let expires_at = now + duration;

   return sqlx::query!(
      "UPDATE sessions SET expires_at = $1, updated_at = $2
      WHERE token_hash = $3 AND expires_at > $4",
      expires_at,
      now,
      token_hash,
      now,
   )
   .execute(db)
   .await
   .map(|_| expires_at);
}
