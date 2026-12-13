use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

/// Owns the PostgreSQL connection pool. Repositories receive this handle;
/// HTTP handlers never receive a raw SQLx pool.
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Connects through the normal application endpoint without session-level SQL settings.
    ///
    /// This is required for transaction-pooled endpoints such as Neon's PgBouncer,
    /// where session-level SET statements are unsupported and can leak between clients.
    pub async fn connect(database_url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        Self::connect_with_session_settings(database_url, max_connections, false).await
    }

    /// Connects through a direct PostgreSQL endpoint and applies per-session timeouts.
    /// Use this for schema migrations, not for transaction-pooled runtime connections.
    pub async fn connect_direct(database_url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        Self::connect_with_session_settings(database_url, max_connections, true).await
    }

    async fn connect_with_session_settings(
        database_url: &str,
        max_connections: u32,
        configure_session: bool,
    ) -> Result<Self, sqlx::Error> {
        const MAX_CONNECT_ATTEMPTS: u32 = 3;

        for attempt in 1..=MAX_CONNECT_ATTEMPTS {
            let result = async {
                let pool = PgPoolOptions::new()
                    .max_connections(max_connections)
                    .acquire_timeout(Duration::from_secs(10))
                    .after_connect(move |connection, _metadata| {
                        Box::pin(async move {
                            if configure_session {
                                // These session settings are only safe on direct PostgreSQL
                                // connections. Neon's transaction pooler does not support SET.
                                sqlx::query("SET statement_timeout = '25s'")
                                    .execute(&mut *connection)
                                    .await?;
                                sqlx::query("SET lock_timeout = '5s'")
                                    .execute(connection)
                                    .await?;
                            }
                            Ok(())
                        })
                    })
                    .connect(database_url)
                    .await?;

                // PoolOptions::connect() opens at least one real connection.
                // This probe additionally verifies that a query succeeds after the
                // per-connection session settings have been applied.
                if let Err(error) = sqlx::query_scalar::<_, i32>("SELECT 1")
                    .fetch_one(&pool)
                    .await
                {
                    pool.close().await;
                    return Err(error);
                }

                Ok(pool)
            }
            .await;

            match result {
                Ok(pool) => return Ok(Self { pool }),
                Err(error)
                    if attempt < MAX_CONNECT_ATTEMPTS
                        && is_retryable_connection_error(&error) =>
                {
                    let delay = Duration::from_secs(u64::from(attempt));
                    tracing::warn!(
                        attempt,
                        max_attempts = MAX_CONNECT_ATTEMPTS,
                        retry_in_seconds = delay.as_secs(),
                        error = %error,
                        "transient PostgreSQL connection failure; retrying"
                    );
                    tokio::time::sleep(delay).await;
                }
                Err(error) => return Err(error),
            }
        }

        unreachable!("the final connection attempt always returns or exits the loop")
    }

    /// Returns the PostgreSQL role used by this pool without exposing connection details.
    pub async fn current_user(&self) -> Result<String, sqlx::Error> {
        sqlx::query_scalar("SELECT current_user")
            .fetch_one(&self.pool)
            .await
    }

    /// Closes the pool and waits for its connections to be returned.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub async fn migrate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // SQLx's PostgreSQL migrator acquires its own session-level advisory lock.
        // Use the direct database connection so that lock remains bound to one session.
        sqlx::migrate!("../../migrations").run(&self.pool).await?;

        // The migration role's default table privileges also apply to SQLx's
        // bookkeeping table. Keep that metadata inaccessible to the runtime role.
        // Local development may not define a separate application role.
        let application_role_exists: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'lifeflow_app')")
                .fetch_one(&self.pool)
                .await?;

        if application_role_exists {
            sqlx::query(
                "REVOKE ALL PRIVILEGES ON TABLE public._sqlx_migrations FROM lifeflow_app",
            )
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}

fn is_retryable_connection_error(error: &sqlx::Error) -> bool {
    match error {
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut => true,
        sqlx::Error::Database(database_error) => database_error
            .code()
            .as_deref()
            .is_some_and(is_retryable_sqlstate),
        _ => false,
    }
}

fn is_retryable_sqlstate(code: &str) -> bool {
    // Class 08: connection exceptions. The remaining codes represent temporary
    // server unavailability, a crash/shutdown in progress, or connection exhaustion.
    code.starts_with("08")
        || matches!(code, "57P01" | "57P02" | "57P03" | "53300")
}

#[cfg(test)]
mod connection_retry_tests {
    use super::is_retryable_sqlstate;

    #[test]
    fn retries_transient_postgres_connection_states() {
        for code in ["08000", "08006", "57P01", "57P02", "57P03", "53300"] {
            assert!(is_retryable_sqlstate(code), "{code} should be retried");
        }
    }

    #[test]
    fn does_not_retry_permanent_configuration_or_authentication_errors() {
        for code in ["28P01", "3D000", "42601", "42P01"] {
            assert!(!is_retryable_sqlstate(code), "{code} should not be retried");
        }
    }
}
