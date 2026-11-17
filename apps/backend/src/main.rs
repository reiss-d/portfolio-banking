mod auth;
mod config;
mod schema;

use anyhow::{Context, Result};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::process::ExitCode;
use std::sync::Arc;
use tracing::{error, trace};
use tracing_subscriber::{EnvFilter, fmt};

/// Temporary re-exports to appease the linter
pub use schema::*;

use config::Config;

pub struct App {
   config: Arc<Config>,
   db: PgPool,
}

#[tokio::main]
async fn main() -> ExitCode {
   let config = match Config::parse() {
      Ok(config) => config,
      Err(error) => {
         // Logger hasn't been initialized yet, so use `eprintln!` instead of `error!`.
         eprintln!("{error:#}");
         return ExitCode::FAILURE;
      },
   };

   initialize_logger(&config);

   return match connect(config).await {
      Ok(_app) => ExitCode::SUCCESS,
      Err(error) => {
         error!("{error:#}");
         ExitCode::FAILURE
      },
   };
}

async fn connect(config: Config) -> Result<App> {
   let db = PgPoolOptions::new()
      .max_connections(config.database_max_connections)
      .connect(&config.database_url())
      .await
      .context(
         "failed to connect to the database (have you run `pnpm db:up`?)",
      )?;

   return Ok(App { config: Arc::new(config), db });
}

/// TODO(perf): could use non-blocking logger
fn initialize_logger(config: &Config) {
   let layer = fmt().pretty().with_env_filter(
      EnvFilter::try_from_default_env()
         .unwrap_or_else(|_| "backend=info".into()),
   );

   if config.compact_log {
      layer.compact().init();
   } else {
      layer.init();
   }

   trace!("logging initialized");
}
