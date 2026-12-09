use sqlx::PgPool;
use crate::modules::project::model::{CreateProject, Project};
#[derive(Clone)]
pub struct ProjectRepository { pool: PgPool }
impl ProjectRepository {
    pub fn new(pool: PgPool) -> Self { Self { pool } }
    pub async fn list(&self) -> Result<Vec<Project>, sqlx::Error> {
        sqlx::query_as::<_, Project>("SELECT id,name,description,outline,created_at,updated_at,archived_at FROM projects WHERE archived_at IS NULL ORDER BY updated_at DESC")
            .fetch_all(&self.pool).await
    }
    pub async fn create(&self, input: CreateProject) -> Result<Project, sqlx::Error> {
        sqlx::query_as::<_, Project>("INSERT INTO projects(name,description,outline) VALUES($1,$2,$3) RETURNING id,name,description,outline,created_at,updated_at,archived_at")
            .bind(input.name).bind(input.description).bind(input.outline).fetch_one(&self.pool).await
    }
}
