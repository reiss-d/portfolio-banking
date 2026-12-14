use domain::{Account, Email, FullName, Password, User, clock::FakeClock};
use std::sync::Arc;

use crate::{
   AppState, Config,
   auth::{self},
};

pub const DEMO_USERS: &[(&str, &str, &str)] = &[
   ("user@example.com", "John Doe", "demo-password"),
   ("alice10@example.com", "Alice Smith", "pet_name!"),
   ("bob-j95@example.com", "Bob Jones", "password123"),
];

type DemoUser = (User, Account);

/// Seeds the database with demo data.
pub async fn run(config: Config) -> anyhow::Result<()> {
   // Set the clock to one year ago.
   let clock = Arc::new(FakeClock::new_days_ago(365));
   let state = AppState::connect(config, clock).await?;
   let _ = seed_users(&state).await?;

   return Ok(());
}

async fn seed_users(state: &AppState) -> anyhow::Result<Vec<DemoUser>> {
   let mut demo_users: Vec<DemoUser> = Vec::new();

   // Sign up the demo users.
   for (email, full_name, password) in DEMO_USERS {
      let email = Email::try_from(*email)?;

      if store::users::exists(&state.db, &email).await? {
         continue; // Demo user already exists.
      }

      let (user, account, _) = auth::sign_up(
         state,
         email,
         FullName::try_from(*full_name)?,
         Password::try_from(*password)?,
      )
      .await?;

      demo_users.push((user, account));
   }

   if demo_users.is_empty() {
      // Demo users already exist.
      return Ok(demo_users);
   }

   // Add transaction history for each demo user.
   for (_user, _account) in &demo_users {
      // TODO: Add transaction history for each demo user.
   }

   return Ok(demo_users);
}

#[cfg(test)]
pub use seed_tests::*;

#[cfg(test)]
mod seed_tests {
   use super::*;

   pub type TestUser = (User, Account);

   pub type TestUsers = Vec<TestUser>;

   pub const TEST_USERS: &[(&str, &str, &str)] = DEMO_USERS;

   #[allow(clippy::missing_panics_doc)]
   pub async fn seed_test_users(state: &AppState) -> anyhow::Result<TestUsers> {
      // NOTE: For now test users are the same as the demo users, however this
      // may change in the future.
      let users = seed_users(state).await?;

      assert!(
         users.len() == TEST_USERS.len(),
         "seeding test users should always return every test user"
      );
      return Ok(users);
   }

   #[allow(clippy::missing_panics_doc)]
   pub fn get_test_user_password(user: &User) -> Password {
      for (email, _, password) in TEST_USERS {
         if user.email.as_str() == *email {
            return Password::try_from(*password)
               .expect("password should be valid");
         }
      }
      panic!("given user is not a test user: {:?}", user.email);
   }
}
