//! Manages every read and write to the database.

pub mod accounts;
pub mod sessions;
pub mod users;

use domain::DatabaseErrorExt;
