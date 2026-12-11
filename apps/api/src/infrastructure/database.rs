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
        // Multiple application/test tasks may start against the same empty database.
        // Serialize schema migration so two processes cannot create the same table.
        let mut lock_tx = self.pool.begin().await
            .map_err(sqlx::migrate::MigrateError::Execute)?;
        sqlx::query("SELECT pg_advisory_xact_lock(72819462031)")
            .execute(&mut *lock_tx)
            .await
            .map_err(sqlx::migrate::MigrateError::Execute)?;

        let migration_result = sqlx::migrate!("../../migrations").run(&self.pool).await;
        lock_tx.commit().await
            .map_err(sqlx::migrate::MigrateError::Execute)?;
        migration_result
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}
