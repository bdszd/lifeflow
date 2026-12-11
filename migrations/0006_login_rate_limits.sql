CREATE TABLE auth_login_attempts (
    username TEXT PRIMARY KEY,
    window_started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    attempts INTEGER NOT NULL DEFAULT 0,
    CHECK (attempts >= 0)
);
