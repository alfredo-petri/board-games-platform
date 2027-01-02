CREATE TABLE example_sessions (
    id uuid PRIMARY KEY,
    reference_digest bytea NOT NULL,
    name text NOT NULL,
    state jsonb NOT NULL,
    format_version smallint NOT NULL,
    created_at timestamptz(3) NOT NULL,
    CONSTRAINT example_sessions_reference_digest_key UNIQUE (reference_digest),
    CONSTRAINT example_sessions_reference_digest_check CHECK (octet_length(reference_digest) = 32)
);
