use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::{
    infrastructure::database::Database,
    modules::activity::model::{Activity, CreateActivity, UpdateActivity},
};

#[derive(Clone)]
pub struct ActivityRepository { database: Database }

impl ActivityRepository {
    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn list(&self, project_id: Option<Uuid>, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>, include_deleted: bool, limit: i64, offset: i64) -> Result<Vec<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at,deleted_at
             FROM activities
             WHERE ($1::uuid IS NULL OR project_id = $1)
               AND ($2::timestamptz IS NULL OR start_at >= $2)
               AND ($3::timestamptz IS NULL OR start_at < $3)
               AND (($4::boolean = TRUE AND deleted_at IS NOT NULL)
                    OR ($4::boolean = FALSE AND deleted_at IS NULL))
             ORDER BY COALESCE(start_at,created_at) DESC
             LIMIT $5 OFFSET $6"
        ).bind(project_id).bind(from).bind(to).bind(include_deleted).bind(limit).bind(offset)
         .fetch_all(self.database.pool()).await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at,deleted_at
             FROM activities WHERE id = $1 AND deleted_at IS NULL"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

    pub async fn create(&self, input: CreateActivity) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "INSERT INTO activities(project_id,title,content,start_at,end_at)
             SELECT $1,$2,$3,$4,$5
             WHERE $1::uuid IS NULL
                OR EXISTS (
                    SELECT 1 FROM projects p
                    WHERE p.id=$1 AND p.archived_at IS NULL
                )
             RETURNING id,project_id,title,content,start_at,end_at,created_at,updated_at,deleted_at"
        ).bind(input.project_id).bind(input.title).bind(input.content)
         .bind(input.start_at).bind(input.end_at).fetch_optional(self.database.pool()).await
    }

    pub async fn update(&self, id: Uuid, input: UpdateActivity) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "UPDATE activities AS a
             SET title = $2, content = $3, start_at = $4, end_at = $5, updated_at = NOW()
             WHERE a.id = $1 AND a.deleted_at IS NULL
               AND (
                 a.project_id IS NULL
                 OR EXISTS (
                   SELECT 1 FROM projects p
                   WHERE p.id = a.project_id AND p.archived_at IS NULL
                 )
               )
             RETURNING a.id,a.project_id,a.title,a.content,a.start_at,a.end_at,a.created_at,a.updated_at,a.deleted_at"
        ).bind(id).bind(input.title).bind(input.content)
         .bind(input.start_at).bind(input.end_at).fetch_optional(self.database.pool()).await
    }
    pub async fn soft_delete(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "UPDATE activities AS a
             SET deleted_at = NOW(), updated_at = NOW()
             WHERE a.id = $1 AND a.deleted_at IS NULL
               AND (a.project_id IS NULL OR EXISTS (SELECT 1 FROM projects p WHERE p.id = a.project_id AND p.archived_at IS NULL))
             RETURNING a.id,a.project_id,a.title,a.content,a.start_at,a.end_at,a.created_at,a.updated_at,a.deleted_at"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

    pub async fn restore(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "UPDATE activities AS a
             SET deleted_at = NULL, updated_at = NOW()
             WHERE a.id = $1 AND a.deleted_at IS NOT NULL
               AND (a.project_id IS NULL OR EXISTS (SELECT 1 FROM projects p WHERE p.id = a.project_id AND p.archived_at IS NULL))
             RETURNING a.id,a.project_id,a.title,a.content,a.start_at,a.end_at,a.created_at,a.updated_at,a.deleted_at"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

}
