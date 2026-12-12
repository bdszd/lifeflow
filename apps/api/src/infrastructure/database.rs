use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

/// Owns the PostgreSQL connection pool. Repositories receive this handle;
/// HTTP handlers never receive a raw SQLx pool.
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(database_url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(10))
            .after_connect(|connection, _metadata| {
                Box::pin(async move {
                    // Bound server-side query execution so a slow or blocked SQL
                    // statement cannot occupy a pool connection indefinitely.
                    sqlx::query("SET statement_timeout = '25s'")
                        .execute(&mut *connection)
                        .await?;
                    // Fail quickly when a migration or write is blocked by a lock.
                    sqlx::query("SET lock_timeout = '5s'")
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            })
            .connect(database_url)
            .await?;
        Ok(Self { pool })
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
