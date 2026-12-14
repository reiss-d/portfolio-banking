use anyhow::{Context, Result};
use domain::Clock;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tracing::info;

use crate::Config;

#[derive(Clone)]
pub struct AppState {
   pub config: Arc<Config>,
   pub clock: Arc<dyn Clock>,
   pub db: PgPool,
}

impl AppState {
   /// Connects to the database and syncs any changed data.
   pub async fn connect(config: Config, clock: Arc<dyn Clock>) -> Result<Self> {
      // NOTE: This function will not be run in tests using sqlx::test since it
      // provides the database as an argument.

      let db = PgPoolOptions::new()
         .max_connections(config.database_max_connections)
         .connect(&config.database_url())
         .await
         .context(
            "failed to connect to the database (have you run `pnpm db:up`?)",
         )?;

      info!("Successfully connected to the database.");

      // TODO(fix): any data (that is defined in rust code) that can change
      // (such as new currencies being added) should be synced with the
      // database here.

      // Migrations should be run here rather than relying on them being
      // run manually using pnpm.
      store::MIGRATOR.run(&db).await?;

      return Ok(Self { config: Arc::new(config), clock, db });
   }
}

#[cfg(test)]
mod test_state {
   use super::*;
   use crate::seed::{TestUsers, seed_test_users};
   use domain::SystemClock;

   impl AppState {
      /// Initializes a database for testing with the system clock.
      pub async fn init_test(db: PgPool) -> anyhow::Result<(Self, TestUsers)> {
         return Self::init_test_w_clock(db, Arc::new(SystemClock::new()))
            .await;
      }

      /// Initializes a database for testing with a the provided clock.
      pub async fn init_test_w_clock<C: Clock + 'static>(
         db: PgPool,
         clock: Arc<C>,
      ) -> anyhow::Result<(Self, TestUsers)> {
         let state = Self { config: Arc::new(Config::parse()?), clock, db };
         let users = seed_test_users(&state).await?;

         return Ok((state, users));
      }
   }
}
