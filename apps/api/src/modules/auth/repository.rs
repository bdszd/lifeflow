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
        let password_hash = Argon2::default().hash_password(password.as_bytes(), &salt)
            .map_err(|error| std::io::Error::other(error.to_string()))?
            .to_string();
        let inserted = sqlx::query("INSERT INTO users (username, password_hash) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(username).bind(password_hash).execute(self.database.pool()).await?;
        if inserted.rows_affected() == 0 {
            let configured_user_exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM users WHERE username = $1)"
            ).bind(username).fetch_one(self.database.pool()).await?;
            if !configured_user_exists {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    "a different LifeFlow account already exists; configured username does not match",
                ).into());
            }
        }
        Ok(())
    }

    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn register_login_attempt(&self, username: &str) -> Result<bool, sqlx::Error> {
        // Only create limiter rows for real accounts. Arbitrary usernames must
        // not be able to grow this table without bound.
        let allowed: Option<bool> = sqlx::query_scalar(
            "INSERT INTO auth_login_attempts (username, window_started_at, attempts) \
             SELECT username, NOW(), 1 FROM users WHERE username = $1 \
             ON CONFLICT (username) DO UPDATE SET \
             attempts = CASE WHEN auth_login_attempts.window_started_at < NOW() - INTERVAL '15 minutes' THEN 1 ELSE auth_login_attempts.attempts + 1 END, \
             window_started_at = CASE WHEN auth_login_attempts.window_started_at < NOW() - INTERVAL '15 minutes' THEN NOW() ELSE auth_login_attempts.window_started_at END \
             RETURNING attempts <= 5"
        ).bind(username).fetch_optional(self.database.pool()).await?;
        Ok(allowed.unwrap_or(true))
    }

    pub async fn clear_login_attempts(&self, username: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM auth_login_attempts WHERE username = $1")
            .bind(username).execute(self.database.pool()).await?;
        Ok(())
    }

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

    pub async fn change_password(&self, user_id: Uuid, password_hash: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.database.pool().begin().await?;
        sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
            .bind(password_hash).bind(user_id).execute(&mut *tx).await?;
        sqlx::query("UPDATE auth_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
            .bind(user_id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn cleanup_expired_sessions(&self) -> Result<u64, sqlx::Error> {
        let result = sqlx::query("DELETE FROM auth_sessions WHERE expires_at <= NOW() OR revoked_at < NOW() - INTERVAL '30 days'")
            .execute(self.database.pool()).await?;
        Ok(result.rows_affected())
    }

    pub async fn revoke_session(&self, token_hash: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE auth_sessions SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL")
            .bind(token_hash).execute(self.database.pool()).await?;
        Ok(())
    }
}
