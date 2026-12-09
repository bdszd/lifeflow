use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::AuthError;

/// Persistable password credential. The plaintext password is never stored.
#[derive(Debug, Clone)]
pub struct PasswordCredential {
    pub user_id: Uuid,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Storage boundary for password credentials. No database implementation is
/// included here, keeping this crate independent from the API and SQL schema.
#[async_trait]
pub trait CredentialRepository: Send + Sync {
    async fn find_password_credential(
        &self,
        user_id: Uuid,
    ) -> Result<Option<PasswordCredential>, AuthError>;

    async fn save_password_credential(
        &self,
        credential: PasswordCredential,
    ) -> Result<(), AuthError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PasswordManager;

impl PasswordManager {
    /// Hash a plaintext password using Argon2id and a fresh random salt.
    pub fn hash(password: &str) -> Result<String, AuthError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| AuthError::PasswordHash(error.to_string()))
    }

    /// Verify a plaintext password against a PHC-encoded Argon2 hash.
    pub fn verify(password: &str, encoded_hash: &str) -> Result<bool, AuthError> {
        let parsed = PasswordHash::new(encoded_hash)
            .map_err(|error| AuthError::PasswordHash(error.to_string()))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_password() {
        let hash = PasswordManager::hash("correct horse battery staple").unwrap();
        assert_ne!(hash, "correct horse battery staple");
        assert!(PasswordManager::verify("correct horse battery staple", &hash).unwrap());
        assert!(!PasswordManager::verify("wrong password", &hash).unwrap());
    }
}
