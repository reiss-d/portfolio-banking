use clap::{Parser, Subcommand};
use domain::SystemClock;
use services::{AppState, config::Config};
use std::process::ExitCode;
use std::sync::Arc;
use tracing::{error, info, trace};
use tracing_subscriber::{EnvFilter, fmt};

#[derive(Parser)]
#[command(about = "The banking ledger's backend cli tool.")]
struct Cli {
   #[command(subcommand)]
   command: Command,
}

impl Cli {
   const fn config(&self) -> &Config {
      match &self.command {
         Command::Serve(config) | Command::Seed(config) => config,
      }
   }
}

#[derive(Subcommand)]
enum Command {
   /// Run the API server.
   Serve(Config),
   /// Seed the database with demo data.
   Seed(Config),
}

#[tokio::main]
async fn main() -> ExitCode {
   let cli = Cli::parse();

   initialize_logger(cli.config());

   return match run(cli).await {
      Ok(()) => ExitCode::SUCCESS,
      Err(error) => {
         error!("{error:#}");
         ExitCode::FAILURE
      },
   };
}

async fn run(cli: Cli) -> anyhow::Result<()> {
   return match cli.command {
      Command::Serve(config) => {
         info!("Serving the API server...");

         let clock = Arc::new(SystemClock::new());
         let _state = AppState::connect(config, clock).await?;

         // TODO: serve the API server.

         Ok(())
      },
      Command::Seed(config) => {
         info!("Seeding the database...");
         services::seed::run(config).await?;

         info!("Successfully seeded the database.");
         Ok(())
      },
   };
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
