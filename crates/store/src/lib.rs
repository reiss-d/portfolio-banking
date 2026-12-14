//! Manages every read and write to the database.

pub mod accounts;
pub mod sessions;
pub mod users;

use domain::DatabaseErrorExt;
use sqlx::migrate::Migrator;

/// Migrations for use in `sqlx::test`.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
