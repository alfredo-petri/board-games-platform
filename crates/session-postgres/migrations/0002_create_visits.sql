CREATE TABLE access_invites (
    id uuid PRIMARY KEY,
    token_digest bytea NOT NULL,
    expires_at timestamptz(3) NOT NULL,
    used boolean NOT NULL DEFAULT false,
    revoked boolean NOT NULL DEFAULT false,
    CONSTRAINT access_invites_token_digest_key UNIQUE (token_digest),
    CONSTRAINT access_invites_token_digest_check CHECK (octet_length(token_digest) = 32)
);

-- At most one visit per invite. Erasing a visit leaves nothing of it in the invite.
CREATE TABLE visits (
    invite_id uuid PRIMARY KEY,
    attempt_digest bytea NOT NULL,
    token_seed bytea NOT NULL,
    token_digest bytea NOT NULL,
    nickname text NOT NULL,
    expires_at timestamptz(3) NOT NULL,
    revoked boolean NOT NULL DEFAULT false,
    CONSTRAINT visits_invite_id_fkey FOREIGN KEY (invite_id) REFERENCES access_invites (id),
    CONSTRAINT visits_attempt_digest_check CHECK (octet_length(attempt_digest) = 32),
    CONSTRAINT visits_token_seed_check CHECK (octet_length(token_seed) = 32),
    CONSTRAINT visits_token_digest_key UNIQUE (token_digest),
    CONSTRAINT visits_token_digest_check CHECK (octet_length(token_digest) = 32),
    CONSTRAINT visits_nickname_check CHECK (char_length(nickname) BETWEEN 1 AND 30)
);
