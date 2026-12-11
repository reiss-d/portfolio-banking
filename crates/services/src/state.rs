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

      return Ok(Self { config: Arc::new(config), clock, db });
   }
}
