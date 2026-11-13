mod config;
mod schema;

use std::process::ExitCode;
use tracing::trace;
use tracing_subscriber::{EnvFilter, fmt};

/// Temporary re-exports to appease the linter
pub use schema::*;

use config::Config;

fn main() -> ExitCode {
   let config = match Config::parse() {
      Ok(config) => config,
      Err(error) => {
         eprintln!("{error:#}");
         return ExitCode::FAILURE;
      },
   };

   initialize_logger(&config);

   return ExitCode::SUCCESS;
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
