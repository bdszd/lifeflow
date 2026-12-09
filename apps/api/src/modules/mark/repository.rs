use uuid::Uuid;
use crate::{infrastructure::database::Database, modules::mark::model::{CreateMark, Mark}};

#[derive(Clone)]
pub struct MarkRepository { database: Database }

impl MarkRepository {
    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn list(&self, project_id: Option<Uuid>, limit: i64, offset: i64) -> Result<Vec<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "SELECT id,project_id,activity_id,title,content,marked_at,created_at,updated_at
             FROM marks WHERE ($1::uuid IS NULL OR project_id = $1)
             ORDER BY COALESCE(marked_at,created_at) DESC LIMIT $2 OFFSET $3"
        ).bind(project_id).bind(limit).bind(offset).fetch_all(self.database.pool()).await
    }

    pub async fn create(&self, input: CreateMark) -> Result<Mark, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "INSERT INTO marks(project_id,activity_id,title,content,marked_at)
             VALUES($1,$2,$3,$4,$5)
             RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at"
        ).bind(input.project_id).bind(input.activity_id).bind(input.title)
         .bind(input.content).bind(input.marked_at).fetch_one(self.database.pool()).await
    }
}
