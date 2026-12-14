use domain::{
   Account, AccountId, AccountKind, AccountName, AccountNumber, AccountOwner,
   Amount, CurrencyCode, Moment, UserId,
};
use sqlx::PgExecutor;

/// Inserts a new account for a user.
pub async fn insert<'c>(
   db: impl PgExecutor<'c>,
   at: &Moment,
   user: UserId,
   name: &AccountName,
   currency: CurrencyCode,
) -> sqlx::Result<Account> {
   let id: AccountId = at.new_id();
   let account_number = sqlx::query_scalar!(
      r#"INSERT INTO accounts (id, kind, user_id, name, currency, created_at)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING account_number AS "account_number: AccountNumber""#,
      id as _,
      AccountKind::User as _,
      user as _,
      name as _,
      currency as _,
      at.time,
   )
   .fetch_one(db)
   .await?;

   return Ok(Account {
      id,
      owner: AccountOwner::User(user),
      account_number,
      name: name.clone(),
      currency,
      balance: Amount::ZERO,
      reserved_amount: Amount::ZERO,
      created_at: at.time,
   });
}
