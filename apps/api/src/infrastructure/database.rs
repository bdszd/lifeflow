use sqlx::{postgres::PgPoolOptions, PgPool};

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
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        // SQLx's PostgreSQL migrator acquires its own session-level advisory lock.
        // Use the direct database connection so that lock remains bound to one session.
        sqlx::migrate!("../../migrations").run(&self.pool).await?;

        // The migration role's default table privileges also apply to SQLx's
        // bookkeeping table. Keep that metadata inaccessible to the runtime role.
        // Local development may not define a separate application role.
        sqlx::query(
            "DO $lifeflow$ BEGIN
                IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'lifeflow_app') THEN
                    EXECUTE 'REVOKE ALL PRIVILEGES ON TABLE public._sqlx_migrations FROM lifeflow_app';
                END IF;
             END $lifeflow$",
        )
        .execute(&self.pool)
        .await
        .map_err(sqlx::migrate::MigrateError::Execute)?;

        Ok(())
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}
