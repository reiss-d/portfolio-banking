use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;

use crate::{
   TransactionId, UserId,
   macros::{define_enum, define_id, define_text},
};

/// Fraud reviews are presented to users when they have a transaction on hold.
///
/// The transaction was flagged as potentially fraudulent, and the user has been
/// asked to review it.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub struct FraudReview {
   pub id: FraudReviewId,
   /// The transaction that is being reviewed.
   pub transaction_id: TransactionId,
   /// The user who is reviewing the transaction.
   pub user_id: UserId,
   /// The user's decision on the transaction.
   pub decision: FraudReviewDecision,
   /// An optional reason for the user's decision.
   pub reason: Option<FraudReviewReason>,
   pub created_at: DateTime<Utc>,
}

define_id! {
   /// A fraud review's unique identifier.
   FraudReviewId
}

define_enum!(
   "fraud_review_decision",
   /// A user's decision on an outgoing transaction that is on hold.
   pub enum FraudReviewDecision {
      /// They confirm that they want this transaction to go through.
      Confirmed,
      /// They want this transaction to be stopped.
      Rejected,
   }
);

define_text! {
   /// The reason the user gave for rejecting a transaction.
   FraudReviewReason { label: "Reason for rejection", max: 500 }
}
