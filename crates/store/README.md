# store

Manages every read and write to the database.

<!-- TODO(docs): Document the purpose of this crate. -->

## Query Principles

All queries will use sqlx's query macros. Although deriving the `sqlx::FromRow` trait reduces boilerplate, it cannot be used with the query macros. The macros offer compile-time safety which is more useful than the convenience of the trait. For example, a misnamed column will result in a compile-time error rather than a runtime error.
