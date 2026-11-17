use anyhow::{Result, anyhow};
use clap::{
   Parser,
   error::{ContextKind, ContextValue, Error, ErrorKind},
};

// NOTE: `RUST_<FLAG>` environment variables must be set in the shell before
// running the application and therefore are not supported here.

/// The runtime configuration created by parsing command line arguments and
/// falling back to environment variables.
#[derive(Parser)]
#[command(version, about)]
pub struct Config {
   /// Name of the database.
   #[arg(long, env)]
   pub postgres_db: String,

   /// User to connect to the database as.
   #[arg(long, env)]
   pub postgres_user: String,

   /// Password of the user.
   #[arg(long, env, hide_env_values = true)]
   pub postgres_password: String,

   /// Port the database is listening on.
   #[arg(long, env)]
   pub postgres_port: u16,

   /// Full database connection URL.
   #[arg(long, env, hide_env_values = true)]
   pub database_url: Option<String>,

   /// Maximum number of connections to the database. Defaults to 10.
   #[arg(long, env, default_value_t = 10)]
   pub database_max_connections: u32,

   /// Use the compact log format (removes file and line numbers).
   #[arg(long, env, default_value_t = false)]
   pub compact_log: bool,
}

impl Config {
   /// Parses the configuration from the command line and environment.
   ///
   /// # Errors
   /// When a required value is not set as an argument or environment variable.
   pub fn parse() -> Result<Self> {
      return match Self::try_parse() {
         Ok(config) => Ok(config),
         Err(error) => {
            if error.kind() == ErrorKind::MissingRequiredArgument {
               Err(missing_values_error(error))
            } else {
               Err(error.into())
            }
         },
      };
   }

   /// The `DATABASE_URL` if set, otherwise one built from the `POSTGRES` variables.
   pub fn database_url(&self) -> String {
      return self.database_url.clone().unwrap_or_else(|| {
         format!(
            "postgres://{}:{}@localhost:{}/{}",
            self.postgres_user,
            self.postgres_password,
            self.postgres_port,
            self.postgres_db
         )
      });
   }
}

/// Describes each missing required value, naming both the argument and the
/// environment variable that can be used to set it.
fn missing_values_error(error: Error) -> anyhow::Error {
   let Some(ContextValue::Strings(usages)) = error.get(ContextKind::InvalidArg)
   else {
      return error.into();
   };

   // Each usage looks like `--postgres-db <POSTGRES_DB>`
   let lines: Vec<String> = usages
      .iter()
      .map(|usage| match usage.split_once(" <") {
         Some((arg, env_var)) => format!(
            "set the environment variable `{}` or the argument `{arg}` ",
            env_var.trim_end_matches('>')
         ),
         None => format!("set `{usage}`"),
      })
      .collect();

   return anyhow!(
      "missing required configuration values:\n  {}",
      lines.join("\n  ")
   );
}
