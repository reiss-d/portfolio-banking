use anyhow::{Context, Result};
use argon2::{
   Argon2,
   password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

/// Hash a password using Argon2.
// TODO(perf): this could be done on another thread
pub fn hash_password(password: &str) -> Result<String> {
   let argon2 = Argon2::default();
   let password_hash = argon2
      .hash_password(password.as_bytes())
      .context("failed to hash password")?
      .to_string();

   return Ok(password_hash);
}

/// Verify a password against a password hash using Argon2.
// TODO(perf): this could be done on another thread
pub fn verify_password(password: &str, password_hash: &str) -> Result<bool> {
   let parsed_hash = PasswordHash::new(password_hash)
      .context("failed to parse password hash")?;
   let result = Argon2::default()
      .verify_password(password.as_bytes(), &parsed_hash)
      .is_ok();

   return Ok(result);
}
