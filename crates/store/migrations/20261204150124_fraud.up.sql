-- A user's decision on an outgoing transaction that is on hold.
CREATE TYPE fraud_review_decision AS ENUM (
   -- They confirm that they want this transaction to go through.
   'confirmed',
   -- They want this transaction to be stopped.
   'rejected'
);

-- Fraud reviews are presented to users when they have a transaction on hold.
--
-- The transaction was flagged as potentially fraudulent, and the user has been
-- asked to review it.
CREATE TABLE fraud_reviews (
   id uuid PRIMARY KEY,
   -- The transaction that is being reviewed.
   transaction_id uuid NOT NULL UNIQUE REFERENCES transactions (id),
   -- The user who is reviewing the transaction.
   user_id uuid NOT NULL REFERENCES users (id),
   -- The user's decision on the transaction.
   decision fraud_review_decision NOT NULL,
   -- An optional reason for the user's decision.
   reason text CHECK (char_length(reason) BETWEEN 1 AND 500),
   created_at timestamptz NOT NULL DEFAULT now(),

   CONSTRAINT fraud_reviews_only_rejected_has_reason CHECK (
      decision = 'rejected' OR reason IS NULL
   )
);
