use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::mark::model::{CreateMark, Mark, UpdateMark},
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
        include_deleted: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "SELECT id, project_id, activity_id, title, content, marked_at, created_at, updated_at, deleted_at
             FROM marks
             WHERE ($1::uuid IS NULL OR project_id = $1)
               AND (($2::boolean = TRUE AND deleted_at IS NOT NULL)
                    OR ($2::boolean = FALSE AND deleted_at IS NULL))
             ORDER BY COALESCE(marked_at, created_at) DESC
             LIMIT $3 OFFSET $4",
        )
        .bind(project_id)
        .bind(include_deleted)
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
                   SELECT 1 FROM activities a
                   WHERE a.id = $2 AND a.project_id = p.id AND a.deleted_at IS NULL
                 )
               )
             RETURNING id, project_id, activity_id, title, content, marked_at, created_at, updated_at, deleted_at",
        )
        .bind(input.project_id)
        .bind(input.activity_id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.marked_at)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn update(&self, id: Uuid, input: UpdateMark) -> Result<Option<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "UPDATE marks AS m
             SET title = $2, content = $3, marked_at = $4, updated_at = NOW()
             WHERE m.id = $1
               AND m.deleted_at IS NULL
               AND EXISTS (
                 SELECT 1 FROM projects p
                 WHERE p.id = m.project_id AND p.archived_at IS NULL
               )
             RETURNING m.id, m.project_id, m.activity_id, m.title, m.content, m.marked_at, m.created_at, m.updated_at, m.deleted_at",
        )
        .bind(id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.marked_at)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn soft_delete(&self, id: Uuid) -> Result<Option<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "UPDATE marks AS m
             SET deleted_at = NOW(), updated_at = NOW()
             WHERE m.id = $1 AND m.deleted_at IS NULL
               AND EXISTS (SELECT 1 FROM projects p WHERE p.id = m.project_id AND p.archived_at IS NULL)
             RETURNING m.id, m.project_id, m.activity_id, m.title, m.content, m.marked_at, m.created_at, m.updated_at, m.deleted_at",
        )
        .bind(id)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn restore(&self, id: Uuid) -> Result<Option<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "UPDATE marks AS m
             SET deleted_at = NULL, updated_at = NOW()
             WHERE m.id = $1 AND m.deleted_at IS NOT NULL
               AND EXISTS (SELECT 1 FROM projects p WHERE p.id = m.project_id AND p.archived_at IS NULL)
             RETURNING m.id, m.project_id, m.activity_id, m.title, m.content, m.marked_at, m.created_at, m.updated_at, m.deleted_at",
        )
        .bind(id)
        .fetch_optional(self.database.pool())
        .await
    }
}
