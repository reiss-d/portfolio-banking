use anyhow::Context;
use argon2::{
   Argon2,
   password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use domain::{
   Account, AccountName, ClockMoment, CurrencyCode, Email, FullName, Moment,
   Password, Session, User, UserCredentials, UserId,
};
use sha2::{Digest, Sha256};
use sqlx::PgExecutor;

use crate::{AppState, Config};

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
   #[error("The email or password is incorrect.")]
   InvalidCredentials,
   #[error(transparent)]
   CreateUser(#[from] store::users::CreateUserError),
   #[error(transparent)]
   Database(#[from] sqlx::Error),
   #[error(transparent)]
   Internal(#[from] anyhow::Error),
}

type AuthResult<T> = Result<T, AuthError>;

/// Creates a new user.
///
/// Opens their first account with an initial deposit.
///
/// Returns the user, account and session.
pub async fn sign_up(
   state: &AppState,
   email: Email,
   full_name: FullName,
   password: Password,
) -> AuthResult<(User, Account, Session)> {
   let password_hash = hash_password(password.expose())?;
   let at = state.clock.moment();
   let account_name = AccountName::default();

   let mut tx = state.db.begin().await?;

   // Create the new user.
   let user =
      store::users::insert(&mut *tx, &at, &email, &full_name, &password_hash)
         .await?;
   // Create their first account.
   let account = store::accounts::insert(
      &mut *tx,
      &at,
      user.id,
      &account_name,
      CurrencyCode::GBP,
   )
   .await?;

   // Joining the bank takes a cash deposit. It arrives as an external
   // transaction, like any money from outside the bank.
   let _opening_deposit = state.config.initial_deposit_amount;
   // TODO(fix): create an external transaction for the opening deposit

   // Create their new session.
   let session =
      create_session(&mut *tx, &state.clock.moment(), &state.config, user.id)
         .await?;

   tx.commit().await?;
   return Ok((user, account, session));
}

/// Signs in a user using their credentials.
///
/// Returns the user and their session.
pub async fn sign_in(
   state: &AppState,
   email: &Email,
   password: &Password,
) -> AuthResult<(User, Session)> {
   let UserCredentials { user, password_hash } =
      store::users::credentials(&state.db, email)
         .await?
         .ok_or(AuthError::InvalidCredentials)?;

   if !verify_password(password.expose(), &password_hash)? {
      return Err(AuthError::InvalidCredentials);
   }

   let session = create_session(
      &state.db,
      &state.clock.moment(),
      &state.config,
      user.id,
   )
   .await?;
   return Ok((user, session));
}

/// Signs out a user by deleting their session.
pub async fn sign_out<'c>(
   db: impl PgExecutor<'c>,
   token: &str,
) -> sqlx::Result<()> {
   return store::sessions::delete(db, &hash_session_token(token)).await;
}

/// Creates a new session for a user.
async fn create_session<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   config: &Config,
   user: UserId,
) -> sqlx::Result<Session> {
   let token = generate_session_token();
   let expires_at = store::sessions::insert(
      db,
      at,
      &hash_session_token(&token),
      user,
      config.session_ttl_days,
   )
   .await?;

   return Ok(Session { token, expires_at });
}

/// Refreshes a user's session (if it hasn't expired) by updating its expiry
/// time.
pub async fn refresh_session<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   config: &Config,
   token: String,
) -> sqlx::Result<Session> {
   let expires_at = store::sessions::refresh(
      db,
      at,
      &hash_session_token(&token),
      config.session_ttl_days,
   )
   .await?;

   return Ok(Session { token, expires_at });
}

/// Gets the user from the given session token (if it hasn't expired).
pub async fn session_user<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   token: &str,
) -> sqlx::Result<Option<User>> {
   return store::sessions::user(db, at, &hash_session_token(token)).await;
}

/// Hash a password using Argon2.
// TODO(perf): this could be done on another thread
fn hash_password(password: &str) -> anyhow::Result<String> {
   let argon2 = Argon2::default();
   let password_hash = argon2
      .hash_password(password.as_bytes())
      .context("failed to hash password")?
      .to_string();

   return Ok(password_hash);
}

/// Verify a password against a password hash using Argon2.
///
/// Returns `true` if the password is correct, `false` otherwise.
// TODO(perf): this could be done on another thread
fn verify_password(
   password: &str,
   password_hash: &str,
) -> anyhow::Result<bool> {
   let parsed_hash = PasswordHash::new(password_hash)
      .context("failed to parse password hash")?;
   let result = Argon2::default()
      .verify_password(password.as_bytes(), &parsed_hash)
      .is_ok();

   return Ok(result);
}

/// Generates a random session token.
fn generate_session_token() -> String {
   // Inspired by the `tower-sessions` crate.
   return URL_SAFE_NO_PAD.encode(rand::random::<[u8; 16]>());
}

/// Hashes a session token using SHA-256.
fn hash_session_token(token: &str) -> String {
   let digest = Sha256::digest(token.as_bytes());
   return hex::encode(digest);
}

#[cfg(test)]
mod tests {
   use anyhow::Result;
   use sqlx::PgPool;
   use store::MIGRATOR;

   use super::*;
   use crate::seed::get_test_user_password;

   #[sqlx::test(migrator = "MIGRATOR")]
   async fn sign_up_with_valid_credentials(db: PgPool) -> Result<()> {
      let (state, _) = AppState::init_test(db).await?;

      let email = Email::try_from("test-user@example.com")?;
      let full_name = FullName::try_from("Test User")?;
      let password = Password::try_from("password123")?;

      let (user, _, _) =
         sign_up(&state, email.clone(), full_name.clone(), password).await?;

      assert_eq!(user.email, email);
      assert_eq!(user.full_name, full_name);

      return Ok(());
   }

   #[sqlx::test(migrator = "MIGRATOR")]
   async fn sign_in_with_valid_credentials(db: PgPool) -> Result<()> {
      let (state, users) = AppState::init_test(db).await?;

      for (user, _) in &users {
         let password = get_test_user_password(user);
         let (user1, _) = sign_in(&state, &user.email, &password).await?;

         assert_eq!(user.email, user1.email);
      }

      return Ok(());
   }

   // TODO(test): add tests for other auth functions.
}
