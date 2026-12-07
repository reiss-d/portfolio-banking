//! Manages every read and write to the database.
//!
pub mod users;

use domain::{Email, FullName, User, UserId};
use sqlx::{PgExecutor, PgTransaction};

use domain::DatabaseErrorExt;
