mod schema;

use std::{env, process::ExitCode};
use tracing::trace;
use tracing_subscriber::{EnvFilter, fmt};

/// Temporary re-exports to appease the linter
pub use schema::*;

fn main() -> ExitCode {
   initialize_logger();
   return ExitCode::SUCCESS;
}

/// TODO(perf): could use non-blocking logger
fn initialize_logger() {
   let compact = env::var("COMPACT_LOG")
      .unwrap_or_default()
      .to_uppercase()
      == "TRUE";

   let layer = fmt().pretty().with_env_filter(
      EnvFilter::try_from_default_env()
         .unwrap_or_else(|_| "backend=info".into()),
   );

   if compact {
      layer.compact().init();
   } else {
      layer.init();
   }

   trace!("logging initialized");
}
