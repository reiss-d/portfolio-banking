//! Manages every read and write to the database.

pub mod accounts;
pub mod users;

pub mod sessions;

use domain::DatabaseErrorExt;
