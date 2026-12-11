use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::mark::model::{CreateMark, Mark},
};

#[derive(Clone)]
pub struct MarkRepository {
    database: Database,
}

impl MarkRepository {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub async fn list(
        &self,
        project_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "SELECT id, project_id, activity_id, title, content, marked_at, created_at, updated_at
             FROM marks
             WHERE ($1::uuid IS NULL OR project_id = $1)
             ORDER BY COALESCE(marked_at, created_at) DESC
             LIMIT $2 OFFSET $3",
        )
        .bind(project_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(self.database.pool())
        .await
    }

    pub async fn create(&self, input: CreateMark) -> Result<Option<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "INSERT INTO marks (project_id, activity_id, title, content, marked_at)
             SELECT p.id, $2, $3, $4, $5
             FROM projects p
             WHERE p.id = $1
               AND p.archived_at IS NULL
               AND (
                 $2::uuid IS NULL
                 OR EXISTS (
                   SELECT 1
                   FROM activities a
                   WHERE a.id = $2
                     AND a.project_id = p.id
                     AND a.deleted_at IS NULL
                 )
               )
             RETURNING id, project_id, activity_id, title, content, marked_at, created_at, updated_at",
        )
        .bind(input.project_id)
        .bind(input.activity_id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.marked_at)
        .fetch_optional(self.database.pool())
        .await
    }
}
