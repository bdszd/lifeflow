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
        sqlx::migrate!("../../migrations").run(&self.pool).await
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}
