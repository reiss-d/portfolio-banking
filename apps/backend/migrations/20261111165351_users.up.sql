-- Users who own an account.
CREATE TABLE users (
   id uuid PRIMARY KEY DEFAULT uuidv7(),
   email text NOT NULL UNIQUE,
   full_name text NOT NULL,
   -- Password hashed using argon2.
   password_hash text NOT NULL,
   created_at timestamptz NOT NULL DEFAULT now(),
   updated_at timestamptz NOT NULL DEFAULT now(),

   CONSTRAINT users_email_is_lowercase CHECK (email = lower(email)),
   CONSTRAINT users_email_format CHECK (email ~ '^[^@\s]+@[^@\s]+$'),
   CONSTRAINT users_email_max_length CHECK (length(email) <= 320),
   CONSTRAINT users_full_name_not_empty CHECK (full_name != ''),
   CONSTRAINT users_full_name_max_length CHECK (length(full_name) <= 100)
);

CREATE UNIQUE INDEX idx_users_email ON users (email);

-- Users login sessions.
CREATE TABLE sessions (
   id uuid PRIMARY KEY DEFAULT uuidv7(),
   -- The user this session belongs to.
   user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
   -- SHA-256 hash of a random token. Original token is returned to the user in
   -- a cookie. Storing the hashed token means if this table is leaked, the 
   -- token cannot be used to authenticate.
   token_hash text NOT NULL UNIQUE,
   -- When the session expires.
   expires_at timestamptz NOT NULL,
   created_at timestamptz NOT NULL DEFAULT now(),
   -- When the session was last refreshed.
   updated_at timestamptz NOT NULL DEFAULT now(),

   CONSTRAINT sessions_valid_token_hash CHECK (
      token_hash ~ '^[a-fA-F0-9]{64}$'
   ),
   CONSTRAINT sessions_valid_expiry CHECK (expires_at > now())
);

CREATE INDEX idx_sessions_user_id ON sessions (user_id);
