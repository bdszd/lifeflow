use crate::{infrastructure::database::Database, modules::project::model::{CreateProject, Project}};
use sqlx::Error;

#[derive(Clone)]
pub struct ProjectRepository { database: Database }

impl ProjectRepository {
    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn list(&self, include_archived: bool, limit: i64, offset: i64) -> Result<Vec<Project>, Error> {
        sqlx::query_as::<_, Project>(
            "SELECT id,name,description,outline,created_at,updated_at,archived_at
             FROM projects
             WHERE ($1::boolean OR archived_at IS NULL)
             ORDER BY updated_at DESC LIMIT $2 OFFSET $3"
        ).bind(include_archived).bind(limit).bind(offset).fetch_all(self.database.pool()).await
    }

    pub async fn create(&self, input: CreateProject) -> Result<Project, Error> {
        sqlx::query_as::<_, Project>(
            "INSERT INTO projects(name,description,outline) VALUES($1,$2,$3)
             RETURNING id,name,description,outline,created_at,updated_at,archived_at"
        ).bind(input.name).bind(input.description).bind(input.outline)
         .fetch_one(self.database.pool()).await
    }
}
