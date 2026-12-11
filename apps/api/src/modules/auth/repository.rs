use argon2::{password_hash::{rand_core::OsRng, SaltString}, Argon2, PasswordHasher};
use chrono::{DateTime, Duration, Utc};
use sqlx::Row;
use uuid::Uuid;

use crate::infrastructure::database::Database;

pub struct AuthRepository {
    database: Database,
}

impl AuthRepository {
    pub async fn create_initial_user(&self, username: &str, password: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default().hash_password(password.as_bytes(), &salt)?.to_string();
        sqlx::query("INSERT INTO users (username, password_hash) VALUES ($1, $2) ON CONFLICT (username) DO NOTHING")
            .bind(username).bind(password_hash).execute(self.database.pool()).await?;
        Ok(())
    }

    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn find_user(&self, username: &str) -> Result<Option<(Uuid, String, bool)>, sqlx::Error> {
        let row = sqlx::query("SELECT id, password_hash, is_active FROM users WHERE username = $1")
            .bind(username).fetch_optional(self.database.pool()).await?;
        row.map(|r| Ok((r.try_get("id")?, r.try_get("password_hash")?, r.try_get("is_active")?))).transpose()
    }

    pub async fn create_session(&self, user_id: Uuid, token_hash: &str, lifetime_days: i64) -> Result<DateTime<Utc>, sqlx::Error> {
        let expires_at = Utc::now() + Duration::days(lifetime_days);
        sqlx::query("INSERT INTO auth_sessions (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
            .bind(user_id).bind(token_hash).bind(expires_at)
            .execute(self.database.pool()).await?;
        Ok(expires_at)
    }

    pub async fn is_session_valid(&self, token_hash: &str) -> Result<bool, sqlx::Error> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM auth_sessions s JOIN users u ON u.id = s.user_id WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > NOW() AND u.is_active = TRUE)"
        ).bind(token_hash).fetch_one(self.database.pool()).await?;
        Ok(exists)
    }

    pub async fn find_user_for_session(&self, token_hash: &str) -> Result<Option<(Uuid, String)>, sqlx::Error> {
        let row = sqlx::query("SELECT u.id, u.username FROM auth_sessions s JOIN users u ON u.id = s.user_id WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > NOW() AND u.is_active = TRUE")
            .bind(token_hash).fetch_optional(self.database.pool()).await?;
        row.map(|r| Ok((r.try_get("id")?, r.try_get("username")?))).transpose()
    }

    pub async fn revoke_session(&self, token_hash: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE auth_sessions SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL")
            .bind(token_hash).execute(self.database.pool()).await?;
        Ok(())
    }
}
