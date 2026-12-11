use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::project::model::{CreateProject, Project, ProjectOutlineVersion, UpdateProject},
};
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
             ORDER BY updated_at DESC, created_at DESC
             LIMIT $2 OFFSET $3"
        ).bind(include_archived).bind(limit).bind(offset).fetch_all(self.database.pool()).await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Project>, Error> {
        sqlx::query_as::<_, Project>(
            "SELECT id,name,description,outline,created_at,updated_at,archived_at
             FROM projects WHERE id = $1"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

    pub async fn create(&self, input: CreateProject) -> Result<Project, Error> {
        let mut tx = self.database.pool().begin().await?;
        let project = sqlx::query_as::<_, Project>(
            "INSERT INTO projects(name,description,outline) VALUES($1,$2,$3)
             RETURNING id,name,description,outline,created_at,updated_at,archived_at"
        )
        .bind(input.name)
        .bind(input.description)
        .bind(input.outline)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO project_outline_versions (project_id, version, content)
             VALUES ($1, 1, COALESCE($2, ''))"
        )
        .bind(project.id)
        .bind(&project.outline)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(project)
    }

    pub async fn update(&self, id: Uuid, input: UpdateProject) -> Result<Option<Project>, Error> {
        let mut tx = self.database.pool().begin().await?;
        let project = sqlx::query_as::<_, Project>(
            "UPDATE projects
             SET name = $2, description = $3, outline = $4, updated_at = NOW()
             WHERE id = $1 AND archived_at IS NULL
             RETURNING id,name,description,outline,created_at,updated_at,archived_at"
        )
        .bind(id)
        .bind(input.name)
        .bind(input.description)
        .bind(input.outline)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(ref row) = project {
            sqlx::query(
                "UPDATE project_outline_versions
                 SET content = COALESCE($2, ''), updated_at = NOW()
                 WHERE project_id = $1
                   AND version = (SELECT MAX(version) FROM project_outline_versions WHERE project_id = $1)"
            )
            .bind(id)
            .bind(&row.outline)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(project)
    }

    pub async fn set_archived(&self, id: Uuid, archived: bool) -> Result<Option<Project>, Error> {
        sqlx::query_as::<_, Project>(
            "UPDATE projects
             SET archived_at = CASE WHEN $2 THEN COALESCE(archived_at, NOW()) ELSE NULL END,
                 updated_at = NOW()
             WHERE id = $1
             RETURNING id,name,description,outline,created_at,updated_at,archived_at"
        ).bind(id).bind(archived).fetch_optional(self.database.pool()).await
    }
    pub async fn list_outline_versions(&self, project_id: Uuid) -> Result<Vec<ProjectOutlineVersion>, Error> {
        sqlx::query_as::<_, ProjectOutlineVersion>(
            "SELECT project_id, version, content, created_at, updated_at
             FROM project_outline_versions
             WHERE project_id = $1
             ORDER BY version DESC"
        )
        .bind(project_id)
        .fetch_all(self.database.pool())
        .await
    }

    pub async fn create_outline_version(&self, project_id: Uuid) -> Result<Option<ProjectOutlineVersion>, Error> {
        let mut tx = self.database.pool().begin().await?;
        let active = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects WHERE id = $1 AND archived_at IS NULL FOR UPDATE"
        )
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
        if active.is_none() {
            tx.rollback().await?;
            return Ok(None);
        }
        let next_version = sqlx::query_scalar::<_, i32>(
            "SELECT COALESCE(MAX(version), 0) + 1 FROM project_outline_versions WHERE project_id = $1"
        )
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;
        let row = sqlx::query_as::<_, ProjectOutlineVersion>(
            "INSERT INTO project_outline_versions (project_id, version, content)
             SELECT $1, $2, COALESCE(outline, '')
             FROM projects WHERE id = $1 AND archived_at IS NULL
             RETURNING project_id, version, content, created_at, updated_at"
        )
        .bind(project_id)
        .bind(next_version)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn update_outline_version(&self, project_id: Uuid, version: i32, content: String) -> Result<Option<ProjectOutlineVersion>, Error> {
        let mut tx = self.database.pool().begin().await?;
        let active = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects WHERE id = $1 AND archived_at IS NULL FOR UPDATE"
        )
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
        if active.is_none() {
            tx.rollback().await?;
            return Ok(None);
        }
        let current_version = sqlx::query_scalar::<_, i32>(
            "SELECT COALESCE(MAX(version), 0) FROM project_outline_versions WHERE project_id = $1"
        )
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;
        if version != current_version {
            tx.rollback().await?;
            return Ok(None);
        }
        let row = sqlx::query_as::<_, ProjectOutlineVersion>(
            "UPDATE project_outline_versions
             SET content = $3, updated_at = NOW()
             WHERE project_id = $1 AND version = $2
             RETURNING project_id, version, content, created_at, updated_at"
        )
        .bind(project_id)
        .bind(version)
        .bind(content)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(ref version_row) = row {
            sqlx::query("UPDATE projects SET outline = $2, updated_at = NOW() WHERE id = $1")
                .bind(project_id)
                .bind(&version_row.content)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(row)
    }

}
