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

    pub async fn list(&self, project_id: Option<Uuid>, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>, limit: i64, offset: i64) -> Result<Vec<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at
             FROM activities
             WHERE ($1::uuid IS NULL OR project_id = $1)
               AND ($2::timestamptz IS NULL OR start_at >= $2)
               AND ($3::timestamptz IS NULL OR start_at < $3)
             ORDER BY COALESCE(start_at,created_at) DESC
             LIMIT $4 OFFSET $5"
        ).bind(project_id).bind(from).bind(to).bind(limit).bind(offset)
         .fetch_all(self.database.pool()).await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at
             FROM activities WHERE id = $1"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

    pub async fn create(&self, input: CreateActivity) -> Result<Activity, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "INSERT INTO activities(project_id,title,content,start_at,end_at)
             VALUES($1,$2,$3,$4,$5)
             RETURNING id,project_id,title,content,start_at,end_at,created_at,updated_at"
        ).bind(input.project_id).bind(input.title).bind(input.content)
         .bind(input.start_at).bind(input.end_at).fetch_one(self.database.pool()).await
    }

    pub async fn update(&self, id: Uuid, input: UpdateActivity) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "UPDATE activities AS a
             SET title = $2, content = $3, start_at = $4, end_at = $5, updated_at = NOW()
             WHERE a.id = $1
               AND (
                 a.project_id IS NULL
                 OR EXISTS (
                   SELECT 1 FROM projects p
                   WHERE p.id = a.project_id AND p.archived_at IS NULL
                 )
               )
             RETURNING a.id,a.project_id,a.title,a.content,a.start_at,a.end_at,a.created_at,a.updated_at"
        ).bind(id).bind(input.title).bind(input.content)
         .bind(input.start_at).bind(input.end_at).fetch_optional(self.database.pool()).await
    }
}
