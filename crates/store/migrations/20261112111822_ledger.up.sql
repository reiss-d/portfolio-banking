-- A journal entry is a balanced movement of money between accounts. It can be
-- made up of two or more postings that must sum to zero. Entries cannot be
-- deleted and can only be undone by creating a new reversal entry, this way
-- we can always track the history of all transactions.
--
-- Entries are only created when a transaction is posted, therefore this table
-- only records money movements that actually happen.
CREATE TABLE journal_entries (
   id uuid PRIMARY KEY DEFAULT uuidv7(),
   -- The kind of currency being moved.
   currency currency_code NOT NULL,
   -- Set if this entry reverses a previous entry.
   reverses_id uuid UNIQUE REFERENCES journal_entries (id),
   created_at timestamptz NOT NULL DEFAULT now(),

   -- An entry cannot reverse itself.
   CONSTRAINT journal_entries_cannot_reverse_self CHECK (reverses_id <> id)
);

-- A posting is one debit or credit line of a journal entry. Postings cannot be
-- deleted, and can only be undone by a reversal journal entry.
CREATE TABLE postings (
   id uuid PRIMARY KEY DEFAULT uuidv7(),
   -- The journal entry this posting belongs to.
   journal_entry_id uuid NOT NULL REFERENCES journal_entries (id),
   -- The account being credited or debited.
   account_id uuid NOT NULL REFERENCES accounts (id),
   -- The amount being credited or debited. Positive is a credit, negative is a debit.
   amount bigint NOT NULL CHECK (amount <> 0)
);

CREATE INDEX idx_postings_journal_entry_id ON postings (journal_entry_id);
CREATE INDEX idx_postings_account_id ON postings (account_id);
