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

    async fn lock_active_project(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project_id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let locked = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects WHERE id=$1 AND archived_at IS NULL FOR UPDATE",
        )
        .bind(project_id)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(locked.is_some())
    }

    async fn mark_project_id(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        mark_id: Uuid,
        currently_active: bool,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        let query = if currently_active {
            "SELECT project_id FROM marks WHERE id=$1 AND deleted_at IS NULL"
        } else {
            "SELECT project_id FROM marks WHERE id=$1 AND deleted_at IS NOT NULL"
        };
        sqlx::query_scalar::<_, Uuid>(query)
            .bind(mark_id)
            .fetch_optional(&mut **tx)
            .await
    }

    pub async fn list(
        &self,
        project_id: Option<Uuid>,
        include_deleted: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Mark>, sqlx::Error> {
        sqlx::query_as::<_, Mark>(
            "SELECT id,project_id,activity_id,title,content,marked_at,created_at,updated_at,deleted_at
             FROM marks
             WHERE ($1::uuid IS NULL OR project_id=$1)
               AND (($2::boolean=TRUE AND deleted_at IS NOT NULL)
                    OR ($2::boolean=FALSE AND deleted_at IS NULL))
             ORDER BY COALESCE(marked_at,created_at) DESC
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
        let mut tx = self.database.pool().begin().await?;
        if !Self::lock_active_project(&mut tx, input.project_id).await? {
            tx.rollback().await?;
            return Ok(None);
        }

        if let Some(activity_id) = input.activity_id {
            let valid_activity = sqlx::query_scalar::<_, Uuid>(
                "SELECT id FROM activities
                 WHERE id=$1 AND project_id=$2 AND deleted_at IS NULL",
            )
            .bind(activity_id)
            .bind(input.project_id)
            .fetch_optional(&mut *tx)
            .await?;
            if valid_activity.is_none() {
                tx.rollback().await?;
                return Ok(None);
            }
        }

        let row = sqlx::query_as::<_, Mark>(
            "INSERT INTO marks(project_id,activity_id,title,content,marked_at)
             VALUES($1,$2,$3,$4,$5)
             RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at,deleted_at",
        )
        .bind(input.project_id)
        .bind(input.activity_id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.marked_at)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(Some(row))
    }

    pub async fn update(&self, id: Uuid, input: UpdateMark) -> Result<Option<Mark>, sqlx::Error> {
        self.set_mark(id, true, Some(input)).await
    }

    pub async fn soft_delete(&self, id: Uuid) -> Result<Option<Mark>, sqlx::Error> {
        self.set_mark(id, true, None).await
    }

    pub async fn restore(&self, id: Uuid) -> Result<Option<Mark>, sqlx::Error> {
        self.set_mark(id, false, None).await
    }

    async fn set_mark(
        &self,
        id: Uuid,
        active_row: bool,
        input: Option<UpdateMark>,
    ) -> Result<Option<Mark>, sqlx::Error> {
        let mut tx = self.database.pool().begin().await?;
        let Some(project_id) = Self::mark_project_id(&mut tx, id, active_row).await? else {
            tx.rollback().await?;
            return Ok(None);
        };
        if !Self::lock_active_project(&mut tx, project_id).await? {
            tx.rollback().await?;
            return Ok(None);
        }

        let row = match input {
            Some(input) => sqlx::query_as::<_, Mark>(
                "UPDATE marks SET title=$2,content=$3,marked_at=$4,updated_at=NOW()
                 WHERE id=$1 AND deleted_at IS NULL
                 RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at,deleted_at",
            )
            .bind(id)
            .bind(input.title)
            .bind(input.content)
            .bind(input.marked_at)
            .fetch_optional(&mut *tx)
            .await?,
            None if active_row => sqlx::query_as::<_, Mark>(
                "UPDATE marks SET deleted_at=NOW(),updated_at=NOW()
                 WHERE id=$1 AND deleted_at IS NULL
                 RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at,deleted_at",
            )
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?,
            None => sqlx::query_as::<_, Mark>(
                "UPDATE marks SET deleted_at=NULL,updated_at=NOW()
                 WHERE id=$1 AND deleted_at IS NOT NULL
                 RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at,deleted_at",
            )
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?,
        };

        tx.commit().await?;
        Ok(row)
    }
}
