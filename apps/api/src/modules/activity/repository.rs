use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::activity::model::{Activity, CreateActivity, UpdateActivity},
};

#[derive(Clone)]
pub struct ActivityRepository {
    database: Database,
}

impl ActivityRepository {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    async fn lock_active_project(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project_id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let locked = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects WHERE id = $1 AND archived_at IS NULL FOR UPDATE",
        )
        .bind(project_id)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(locked.is_some())
    }

    async fn lock_activity_project(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        activity_id: Uuid,
    ) -> Result<Option<Option<Uuid>>, sqlx::Error> {
        sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT project_id FROM activities WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(activity_id)
        .fetch_optional(&mut **tx)
        .await
    }

    pub async fn list(
        &self,
        project_id: Option<Uuid>,
        from: Option<DateTime<Utc>>,
        to: Option<DateTime<Utc>>,
        include_deleted: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at
             FROM activities
             WHERE ($1::uuid IS NULL OR project_id = $1)
               AND ($2::timestamptz IS NULL OR start_at >= $2)
               AND ($3::timestamptz IS NULL OR start_at < $3)
               AND (($4::boolean = TRUE AND deleted_at IS NOT NULL)
                    OR ($4::boolean = FALSE AND deleted_at IS NULL))
             ORDER BY COALESCE(start_at,created_at) DESC
             LIMIT $5 OFFSET $6",
        )
        .bind(project_id)
        .bind(from)
        .bind(to)
        .bind(include_deleted)
        .bind(limit)
        .bind(offset)
        .fetch_all(self.database.pool())
        .await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        sqlx::query_as::<_, Activity>(
            "SELECT id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at
             FROM activities WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn create(&self, input: CreateActivity) -> Result<Option<Activity>, sqlx::Error> {
        let mut tx = self.database.pool().begin().await?;

        if let Some(project_id) = input.project_id
            && !Self::lock_active_project(&mut tx, project_id).await?
        {
            tx.rollback().await?;
            return Ok(None);
        }

        let row = sqlx::query_as::<_, Activity>(
            "INSERT INTO activities(project_id,title,content,note,start_at,end_at)
             VALUES($1,$2,$3,$4,$5,$6)
             RETURNING id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at",
        )
        .bind(input.project_id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.note)
        .bind(input.start_at)
        .bind(input.end_at)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(Some(row))
    }

    pub async fn update(
        &self,
        id: Uuid,
        input: UpdateActivity,
    ) -> Result<Option<Activity>, sqlx::Error> {
        let mut tx = self.database.pool().begin().await?;
        let Some(project_id) = Self::lock_activity_project(&mut tx, id).await? else {
            tx.rollback().await?;
            return Ok(None);
        };

        if let Some(project_id) = project_id
            && !Self::lock_active_project(&mut tx, project_id).await?
        {
            tx.rollback().await?;
            return Ok(None);
        }

        let row = sqlx::query_as::<_, Activity>(
            "UPDATE activities
             SET title=$2,content=$3,note=$4,start_at=$5,end_at=$6,updated_at=NOW()
             WHERE id=$1 AND deleted_at IS NULL
             RETURNING id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at",
        )
        .bind(id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.note)
        .bind(input.start_at)
        .bind(input.end_at)
        .fetch_optional(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(row)
    }

    pub async fn soft_delete(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        self.set_deleted(id, true).await
    }

    pub async fn restore(&self, id: Uuid) -> Result<Option<Activity>, sqlx::Error> {
        self.set_deleted(id, false).await
    }

    async fn set_deleted(
        &self,
        id: Uuid,
        deleted: bool,
    ) -> Result<Option<Activity>, sqlx::Error> {
        let mut tx = self.database.pool().begin().await?;
        let project_id = sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT project_id FROM activities WHERE id=$1 AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;

        let project_id = if deleted {
            // Deletion starts from an active row; restoration starts from a deleted row.
            match project_id {
                Some(project_id) => Some(project_id),
                None => {
                    sqlx::query_scalar::<_, Option<Uuid>>(
                        "SELECT project_id FROM activities WHERE id=$1 AND deleted_at IS NULL",
                    )
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await?
                }
            }
        } else {
            project_id
        };

        if project_id.is_none()
            && !sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM activities WHERE id=$1)",
            )
            .bind(id)
            .fetch_one(&mut *tx)
            .await?
        {
            tx.rollback().await?;
            return Ok(None);
        }

        if let Some(project_id) = project_id.flatten()
            && !Self::lock_active_project(&mut tx, project_id).await?
        {
            tx.rollback().await?;
            return Ok(None);
        }

        let query = if deleted {
            "UPDATE activities SET deleted_at=NOW(),updated_at=NOW() WHERE id=$1 AND deleted_at IS NULL
             RETURNING id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at"
        } else {
            "UPDATE activities SET deleted_at=NULL,updated_at=NOW() WHERE id=$1 AND deleted_at IS NOT NULL
             RETURNING id,project_id,title,content,note,start_at,end_at,created_at,updated_at,deleted_at"
        };
        let row = sqlx::query_as::<_, Activity>(query)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(row)
    }
}
