use chrono::{TimeDelta, Utc};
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
   let state = {
      // Set the clock to one year ago.
      let time = Utc::now() - TimeDelta::days(365);
      let clock = Arc::new(FakeClock::new(time));
      AppState::connect(config, clock).await?
   };
   let mut demo_users: Vec<DemoUser> = Vec::new();

   // Sign up the demo users.
   for (email, full_name, password) in DEMO_USERS {
      let email = Email::try_from(*email)?;

      if store::users::exists(&state.db, &email).await? {
         continue; // Demo user already exists.
      }

      let (user, account, _) = auth::sign_up(
         &state,
         email,
         FullName::try_from(*full_name)?,
         Password::try_from(*password)?,
      )
      .await?;

      demo_users.push((user, account));
   }

   if demo_users.is_empty() {
      // Demo users already exist.
      return Ok(());
   }

   // Add transaction history for each demo user.
   for (_user, _account) in demo_users {
      // TODO: Add transaction history for each demo user.
   }

   return Ok(());
}
