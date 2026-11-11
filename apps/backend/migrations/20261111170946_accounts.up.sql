-- The kind of account:
--   1. user: A user owned account.
--   2. asset: The bank's own account for a single currency. It's involved in every
--     payment into or out of the bank.
CREATE TYPE account_kind AS ENUM ('user', 'asset');

-- Asset accounts are numbered 00000001-09999999. User accounts are numbered 10000000-99999999.
CREATE SEQUENCE account_number_seq
   AS integer MINVALUE 10000000 MAXVALUE 99999999 NO CYCLE;

CREATE TABLE accounts (
   id uuid PRIMARY KEY,
   kind account_kind NOT NULL,
   -- NULL for asset accounts. Users can have multiple accounts (no use cases currently).
   user_id uuid REFERENCES users (id),
   -- Eight digit account number. Asset accounts are assigned a fixed number
   -- from the reserved range, user accounts take the next number from the sequence.
   account_number text NOT NULL UNIQUE DEFAULT nextval('account_number_seq')::text,
   -- The name of the account, for example "Current Account" or "GBP Asset Account".
   name text NOT NULL,
   -- The currency stored, for example "GBP" or "USD".
   currency text NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
   -- For user accounts:
   --   The money the user has in the bank. 100000 means the user has 1,000.00.
   --   Currently can only be zero or positive.
   -- For asset accounts:
   --   The bank's own money for this currency, received from outside the bank.
   --   -100000 means the bank holds 1,000.00, it doesn't mean the bank owes anything.
   --   Currently can only be zero or negative (overdrafts are not allowed).
   --
   -- When a user is paid from outside the bank, their balance increases and the bank's asset
   -- balance decreases (the bank holds more money) and vice versa.
   -- Asset balances are stored as negative because journal entries must sum to zero. So if
   -- a user account gets +100000, the asset account gets -100000.
   balance bigint NOT NULL DEFAULT 0,
   -- Money reserved for outgoing transactions that are being screened or on hold.
   reserved_amount bigint NOT NULL DEFAULT 0 CHECK (reserved_amount >= 0),
   created_at timestamptz NOT NULL DEFAULT now(),

   -- User accounts must have a user ID and asset accounts must not.
   CONSTRAINT accounts_valid_user_id CHECK ((kind = 'user') = (user_id IS NOT NULL)),
   -- Account numbers must be within the correct range.
   CONSTRAINT accounts_valid_account_number CHECK (
      account_number ~ '^[0-9]{8}$'
      AND account_number <> '00000000'
      AND (kind = 'asset') = (account_number < '10000000')
   ),
   -- A user account's available balance cannot be negative.
   CONSTRAINT accounts_available_balance_check
      CHECK (kind = 'asset' OR balance - reserved_amount >= 0)
);

CREATE INDEX idx_accounts_user_id ON accounts (user_id);

-- There cannot be more than one asset account per currency.
CREATE UNIQUE INDEX idx_accounts_asset_currency ON accounts (currency)
   WHERE kind = 'asset';
