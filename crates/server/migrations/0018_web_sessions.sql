-- Who is signed in on the site. The token stays in the browser: here there is
-- only its SHA-256, so this table does not let anybody in.
CREATE TABLE web_sessions (
    token bytea PRIMARY KEY,
    account bigint NOT NULL REFERENCES accounts ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL DEFAULT now() + interval '30 days'
);

CREATE INDEX web_sessions_account ON web_sessions (account);
