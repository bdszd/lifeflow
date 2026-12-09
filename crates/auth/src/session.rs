use async_trait::async_trait;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{DateTime, Duration, Utc};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::AuthError;

/// Persisted session state. Only the token digest is stored, never the raw token.
#[derive(Debug, Clone)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct NewSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct IssuedSession {
    /// Return this value to the client once. Do not persist or log it.
    pub token: String,
    pub session: Session,
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn insert(&self, session: NewSession) -> Result<Session, AuthError>;

    async fn find_by_token_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<Session>, AuthError>;

    async fn revoke(
        &self,
        session_id: Uuid,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), AuthError>;

    async fn revoke_all_for_user(
        &self,
        user_id: Uuid,
        revoked_at: DateTime<Utc>,
    ) -> Result<u64, AuthError>;
}

/// Session lifecycle operations over an injected persistence adapter.
pub struct SessionManager<R> {
    repository: R,
    lifetime: Duration,
}

impl<R> SessionManager<R>
where
    R: SessionRepository,
{
    pub fn new(repository: R, lifetime: Duration) -> Self {
        Self { repository, lifetime }
    }

    /// Create a cryptographically random opaque token and persist only its SHA-256 digest.
    pub async fn issue(&self, user_id: Uuid) -> Result<IssuedSession, AuthError> {
        let mut bytes = [0_u8; 32];
        OsRng.fill_bytes(&mut bytes);
        let token = URL_SAFE_NO_PAD.encode(bytes);
        let now = Utc::now();
        let new_session = NewSession {
            id: Uuid::new_v4(),
            user_id,
            token_hash: hash_token(&token),
            created_at: now,
            expires_at: now + self.lifetime,
        };
        let session = self.repository.insert(new_session).await?;
        Ok(IssuedSession { token, session })
    }

    /// Resolve a token to an active session, checking revocation and expiration.
    pub async fn validate(&self, token: &str) -> Result<Session, AuthError> {
        let digest = hash_token(token);
        let session = self.repository.find_by_token_hash(&digest).await?
            .ok_or(AuthError::InvalidSessionToken)?;
        if session.revoked_at.is_some() {
            return Err(AuthError::RevokedSession);
        }
        if session.expires_at <= Utc::now() {
            return Err(AuthError::ExpiredSession);
        }
        Ok(session)
    }

    pub async fn revoke(&self, session_id: Uuid) -> Result<(), AuthError> {
        self.repository.revoke(session_id, Utc::now()).await
    }

    pub async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<u64, AuthError> {
        self.repository.revoke_all_for_user(user_id, Utc::now()).await
    }
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
