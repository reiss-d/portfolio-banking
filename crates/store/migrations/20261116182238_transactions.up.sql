-- The kind of transaction.
CREATE TYPE transaction_kind AS ENUM (
   -- A transfer between two user accounts.
   'transfer',
   -- From/to outside the bank.
   'external',
   -- A reversal of a previous transaction.
   'reversal'
);

-- The direction of a transaction.
CREATE TYPE transaction_direction AS ENUM (
   -- The money is moving out of the account.
   'outgoing',
   -- The money is moving into the account.
   'incoming'
);

-- The lifecycle of a transaction.
CREATE TYPE transaction_status AS ENUM (
   -- Being screened for risk.
   'screening',
   -- Deemed risky and being held for user approval.
   'on_hold',
   -- Was not deemed risky or has been approved.
   'posted',
   -- Was on hold but was rejected manually by a user.
   'declined'
);

-- Why a transaction was declined.
CREATE TYPE decline_reason AS ENUM (
   -- Rejected manually by a user while on hold.
   'user_rejected',
   -- Hold ran out before user approval was received.
   'expired'
);

-- Different kinds of spending and income categories, e.g. Groceries or Salary.
CREATE TABLE categories (
   id text PRIMARY KEY,
   -- The name of the category shown to users.
   name text NOT NULL,
   -- The category is dependent on the direction of the transaction.
   direction transaction_direction NOT NULL
);

-- Well-known businesses that users spend money with, e.g. Amazon.
CREATE TABLE merchants (
   id text PRIMARY KEY,
   -- The name of the merchant shown to users.
   name text NOT NULL,
   -- The default category to assign to a transaction with this merchant.
   category_id text NOT NULL REFERENCES categories (id)
);

-- Stores a note assigned to a transfer between two user owned accounts. Both
-- sides of the transfer can read it, only the sender can write it. Details of
-- the transfer are included in the transactions that reference it.
CREATE TABLE transfers (
   id uuid PRIMARY KEY,
   -- Optional note from the sender, shown to both sides. Will be screened for
   -- risk.
   note text CHECK (char_length(note) BETWEEN 1 AND 250),
   created_at timestamptz NOT NULL DEFAULT now()
);

-- The user facing record of a money movement on one of their accounts.
-- A transaction is created when a money movement is initiated and may be
-- held for risk screening, with its rows updated as it moves through its
-- lifecycle. If a transaction never posts, it's still kept, those that do post
-- can only be undone by creating a new reversal transaction.
-- 
-- Once a transaction posts, only then are they recorded in the ledger as a
-- journal entry and postings.
CREATE TABLE transactions (
   id uuid PRIMARY KEY,
   -- The account this transaction appears on. Always a user account.
   account_id uuid NOT NULL REFERENCES accounts (id),
   -- The other side of the money movement. The bank asset account for
   -- external transactions.
   offset_account_id uuid NOT NULL REFERENCES accounts (id),
   -- Whether money is leaving or arriving in `account_id`.
   direction transaction_direction NOT NULL,
   -- The kind of transaction. Determines which fields are required.
   kind transaction_kind NOT NULL,
   -- Current stage of the transaction's lifecycle.
   status transaction_status NOT NULL,
   -- The amount of money being moved. Always positive.
   amount bigint NOT NULL CHECK (amount > 0),
   -- The currency of the money being moved.
   currency currency_code NOT NULL,
   -- A key used to deduplicate requests, stopping retried requests from
   -- accidentally moving money twice. Set only on transactions that initiated
   -- a money movement e.g. cannot be set on the recipient's side of a transfer.
   idempotency_key uuid,
   -- The transfer this transaction is one side of. Used to read the note.
   -- Set if kind = 'transfer'. 
   transfer_id uuid REFERENCES transfers (id),
   -- Contains the unprocessed text an external transaction arrived with,
   -- e.g. `TST* AMAZON.COM *78923-NY`. Set if kind = 'external'.
   raw_description text CHECK (char_length(raw_description) BETWEEN 1 AND 150),
   -- The transaction this one reverses. Set if kind = 'reversal'.
   reverses_transaction_id uuid UNIQUE REFERENCES transactions (id),
   -- The time the hold expires, after which the transaction is declined as
   -- expired. Set if status = 'on_hold'.
   hold_expires_at timestamptz,
   -- The reason the transaction was declined. Set if status = 'declined'.
   decline_reason decline_reason,
   -- When the transaction was declined. Set if status = 'declined'.
   declined_at timestamptz,
   -- The posting that recorded this transaction in the ledger.
   -- Set if status = 'posted'.
   posting_id uuid UNIQUE REFERENCES postings (id),
   -- When the transaction posted. Set if status = 'posted'.
   posted_at timestamptz,
   -- The category the user manually set for this transaction, overriding
   -- the model's prediction.
   category_override_id text REFERENCES categories (id),
   -- The merchant the user manually set for this transaction, overriding
   -- the model's prediction.
   merchant_override_id text REFERENCES merchants (id),
   created_at timestamptz NOT NULL DEFAULT now(),

   -- An account can't move money between itself.
   CONSTRAINT transactions_no_self_transfer CHECK (
      account_id <> offset_account_id
   ),
   -- The kind of transaction determines which fields are required.
   CONSTRAINT transactions_kind_has_required_fields CHECK (
      (kind = 'transfer') = (transfer_id IS NOT NULL)
      AND (kind = 'external') = (raw_description IS NOT NULL)
      AND (kind = 'reversal') = (reverses_transaction_id IS NOT NULL)
   ),
   -- Only transactions that initiated a money movement have an idempotency key.
   CONSTRAINT transactions_idempotency_key_check CHECK (
      (idempotency_key IS NOT NULL)
      = ((kind = 'external') OR (kind = 'transfer' AND direction = 'outgoing'))
   ),
   -- Held transactions always have an expiry.
   CONSTRAINT transactions_on_hold_has_expiry CHECK (
      (status = 'on_hold') = (hold_expires_at IS NOT NULL)
   ),
   -- Declined transactions have required fields.
   CONSTRAINT transactions_declined_has_required_fields CHECK (
      (status = 'declined') = (decline_reason IS NOT NULL)
      AND (status = 'declined') = (declined_at IS NOT NULL)
   ),
   -- Posted transactions have required fields.
   CONSTRAINT transactions_posted_has_required_fields CHECK (
      (status = 'posted') = (posting_id IS NOT NULL)
      AND (status = 'posted') = (posted_at IS NOT NULL)
   ),
   -- Incoming transactions must always have status 'posted' since they are
   -- never screened,
   CONSTRAINT transactions_incoming_always_posted CHECK (
      NOT (direction = 'incoming' AND status <> 'posted')
   )
);

-- Transactions are sorted by account and ID in descending order.
CREATE INDEX idx_transactions_account_id ON transactions (account_id, id DESC);
-- Transactions with an idempotency key must be unique per account.
CREATE UNIQUE INDEX idx_transactions_idempotency_key
   ON transactions (account_id, idempotency_key)
   WHERE idempotency_key IS NOT NULL;
-- Allows a transfer to look up the transactions involved.
CREATE INDEX idx_transactions_transfer_id ON transactions (transfer_id);
-- A background worker will scan for transactions that are not finalised.
CREATE INDEX idx_transactions_open
   ON transactions (status)
   WHERE status IN ('screening', 'on_hold');
