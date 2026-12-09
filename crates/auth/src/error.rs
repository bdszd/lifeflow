use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("password hashing failed: {0}")]
    PasswordHash(String),
    #[error("invalid session token")]
    InvalidSessionToken,
    #[error("session has expired")]
    ExpiredSession,
    #[error("session has been revoked")]
    RevokedSession,
    #[error("authentication storage failed: {0}")]
    Storage(String),
}
