use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::project::model::{
        CreateProject, CreateTag, Project, ProjectOutlineVersion, Tag, UpdateProject,
    },
};
use sqlx::Error;

#[derive(Clone)]
pub struct ProjectRepository {
    database: Database,
}

impl ProjectRepository {
    // Serialize mutations of the active-project ordering as one collection.
    // The two-part key is reserved for LifeFlow project ordering.
    async fn lock_project_order(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<(), Error> {
        sqlx::query("SELECT pg_advisory_xact_lock(1279872581, 1179408215)")
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    // Serialize tag-set changes per project, then lock both current and requested
    // tag rows before touching project_tags. This keeps tag deletion (tag row ->
    // project_tags cascade) from deadlocking with replacement (project_tags ->
    // tag FK check).
    async fn lock_project_tags(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project_id: Uuid,
        requested_tag_ids: &[Uuid],
    ) -> Result<(), Error> {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
            .bind(project_id)
            .execute(&mut **tx)
            .await?;

        let mut tag_ids = sqlx::query_scalar::<_, Uuid>(
            "SELECT tag_id FROM project_tags WHERE project_id=$1",
        )
        .bind(project_id)
        .fetch_all(&mut **tx)
        .await?;
        tag_ids.extend_from_slice(requested_tag_ids);
        tag_ids.sort_unstable();
        tag_ids.dedup();

        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM tags WHERE id = ANY($1) ORDER BY id FOR KEY SHARE",
        )
        .bind(&tag_ids)
        .fetch_all(&mut **tx)
        .await?;

        Ok(())
    }

    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub async fn list(&self, include_archived: bool, limit: i64, offset: i64) -> Result<Vec<Project>, Error> {
        sqlx::query_as::<_, Project>(
            "SELECT p.id,p.management_id,p.name,p.description,p.outline,p.created_at,p.updated_at,p.archived_at,p.sort_order,
                    COALESCE(ARRAY(SELECT pt.tag_id FROM project_tags pt WHERE pt.project_id=p.id ORDER BY pt.created_at,pt.tag_id), ARRAY[]::uuid[]) AS tags
             FROM projects p
             WHERE ($1::boolean OR p.archived_at IS NULL)
             ORDER BY p.sort_order ASC, p.created_at ASC, p.id ASC
             LIMIT $2 OFFSET $3"
        )
        .bind(include_archived).bind(limit).bind(offset)
        .fetch_all(self.database.pool()).await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Project>, Error> {
        sqlx::query_as::<_, Project>(
            "SELECT p.id,p.management_id,p.name,p.description,p.outline,p.created_at,p.updated_at,p.archived_at,p.sort_order,
                    COALESCE(ARRAY(SELECT pt.tag_id FROM project_tags pt WHERE pt.project_id=p.id ORDER BY pt.created_at,pt.tag_id), ARRAY[]::uuid[]) AS tags
             FROM projects p WHERE p.id=$1"
        ).bind(id).fetch_optional(self.database.pool()).await
    }

    async fn replace_tags(&self, tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, project_id: Uuid, tag_ids: &[Uuid]) -> Result<(), Error> {
        sqlx::query("DELETE FROM project_tags WHERE project_id=$1").bind(project_id).execute(&mut **tx).await?;
        for tag_id in tag_ids {
            sqlx::query("INSERT INTO project_tags(project_id,tag_id) VALUES($1,$2)")
                .bind(project_id).bind(tag_id).execute(&mut **tx).await?;
        }
        Ok(())
    }

    pub async fn create(&self, input: CreateProject) -> Result<Project, Error> {
        let mut tx = self.database.pool().begin().await?;
        Self::lock_project_order(&mut tx).await?;
        let project = sqlx::query_as::<_, Project>(
            "INSERT INTO projects(name,description,outline,sort_order)
             SELECT $1,$2,$3,COALESCE(MAX(sort_order)+1,0) FROM projects WHERE archived_at IS NULL
             RETURNING id,management_id,name,description,outline,created_at,updated_at,archived_at,sort_order,
                       ARRAY[]::uuid[] AS tags"
        )
        .bind(input.name).bind(input.description).bind(input.outline)
        .fetch_one(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO project_outline_versions(project_id,version,content) VALUES($1,1,COALESCE($2,''))"
        ).bind(project.id).bind(&project.outline).execute(&mut *tx).await?;
        self.replace_tags(&mut tx, project.id, &input.tags).await?;
        let tags = input.tags;
        tx.commit().await?;
        Ok(Project { tags, ..project })
    }

    pub async fn update(&self, id: Uuid, input: UpdateProject) -> Result<Option<Project>, Error> {
        let mut tx = self.database.pool().begin().await?;
        Self::lock_project_tags(&mut tx, id, &input.tags).await?;
        let project = sqlx::query_as::<_, Project>(
            "UPDATE projects SET name=$2,description=$3,outline=$4,updated_at=NOW()
             WHERE id=$1 AND archived_at IS NULL
             RETURNING id,management_id,name,description,outline,created_at,updated_at,archived_at,sort_order,
                       ARRAY[]::uuid[] AS tags"
        )
        .bind(id).bind(input.name).bind(input.description).bind(input.outline)
        .fetch_optional(&mut *tx).await?;
        if let Some(mut row) = project {
            sqlx::query(
                "UPDATE project_outline_versions SET content=COALESCE($2,''),updated_at=NOW()
                 WHERE project_id=$1 AND version=(SELECT MAX(version) FROM project_outline_versions WHERE project_id=$1)"
            ).bind(id).bind(&row.outline).execute(&mut *tx).await?;
            self.replace_tags(&mut tx, id, &input.tags).await?;
            row.tags = input.tags;
            tx.commit().await?;
            Ok(Some(row))
        } else {
            tx.rollback().await?;
            Ok(None)
        }
    }

    pub async fn set_archived(&self, id: Uuid, archived: bool) -> Result<Option<Project>, Error> {
        let mut tx = self.database.pool().begin().await?;
        Self::lock_project_order(&mut tx).await?;
        let project = sqlx::query_as::<_, Project>(
            "UPDATE projects SET
             sort_order=CASE WHEN NOT $2 AND archived_at IS NOT NULL THEN COALESCE((SELECT MAX(sort_order)+1 FROM projects WHERE archived_at IS NULL),0) ELSE sort_order END,
             archived_at=CASE WHEN $2 THEN COALESCE(archived_at,NOW()) ELSE NULL END,
             updated_at=NOW() WHERE id=$1
             RETURNING id,management_id,name,description,outline,created_at,updated_at,archived_at,sort_order,
                       COALESCE(ARRAY(SELECT pt.tag_id FROM project_tags pt WHERE pt.project_id=projects.id), ARRAY[]::uuid[]) AS tags"
        ).bind(id).bind(archived).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        Ok(project)
    }

    pub async fn reorder(&self, project_ids: Vec<Uuid>) -> Result<bool, Error> {
        let mut tx = self.database.pool().begin().await?;
        Self::lock_project_order(&mut tx).await?;
        let active_ids = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects WHERE archived_at IS NULL ORDER BY sort_order,created_at,id FOR UPDATE"
        ).fetch_all(&mut *tx).await?;
        let requested: std::collections::HashSet<Uuid> = project_ids.iter().copied().collect();
        let active: std::collections::HashSet<Uuid> = active_ids.iter().copied().collect();
        if requested != active || requested.len() != project_ids.len() {
            tx.rollback().await?;
            return Ok(false);
        }
        for (position, id) in project_ids.iter().enumerate() {
            sqlx::query("UPDATE projects SET sort_order=$2,updated_at=NOW() WHERE id=$1 AND archived_at IS NULL")
                .bind(id).bind(position as i64).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    pub async fn list_tags(&self) -> Result<Vec<Tag>, Error> {
        sqlx::query_as::<_, Tag>("SELECT id,name,created_at FROM tags ORDER BY name ASC")
            .fetch_all(self.database.pool()).await
    }

    pub async fn create_tag(&self, input: CreateTag) -> Result<Tag, Error> {
        sqlx::query_as::<_, Tag>("INSERT INTO tags(name) VALUES($1) RETURNING id,name,created_at")
            .bind(input.name).fetch_one(self.database.pool()).await
    }

    pub async fn delete_tag(&self, id: Uuid) -> Result<bool, Error> {
        let result = sqlx::query("DELETE FROM tags WHERE id=$1").bind(id).execute(self.database.pool()).await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_outline_versions(&self, project_id: Uuid) -> Result<Vec<ProjectOutlineVersion>, Error> {
        sqlx::query_as::<_, ProjectOutlineVersion>(
            "SELECT project_id,version,content,created_at,updated_at FROM project_outline_versions WHERE project_id=$1 ORDER BY version DESC"
        ).bind(project_id).fetch_all(self.database.pool()).await
    }

    pub async fn create_outline_version(&self, project_id: Uuid) -> Result<Option<ProjectOutlineVersion>, Error> {
        let mut tx = self.database.pool().begin().await?;
        let active = sqlx::query_scalar::<_, Uuid>("SELECT id FROM projects WHERE id=$1 AND archived_at IS NULL FOR UPDATE")
            .bind(project_id).fetch_optional(&mut *tx).await?;
        if active.is_none() { tx.rollback().await?; return Ok(None); }
        let next_version = sqlx::query_scalar::<_, i32>("SELECT COALESCE(MAX(version),0)+1 FROM project_outline_versions WHERE project_id=$1")
            .bind(project_id).fetch_one(&mut *tx).await?;
        let row = sqlx::query_as::<_, ProjectOutlineVersion>(
            "INSERT INTO project_outline_versions(project_id,version,content)
             SELECT $1,$2,COALESCE(outline,'') FROM projects WHERE id=$1 AND archived_at IS NULL
             RETURNING project_id,version,content,created_at,updated_at"
        ).bind(project_id).bind(next_version).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn update_outline_version(&self, project_id: Uuid, version: i32, content: String) -> Result<Option<ProjectOutlineVersion>, Error> {
        let mut tx = self.database.pool().begin().await?;
        let active = sqlx::query_scalar::<_, Uuid>("SELECT id FROM projects WHERE id=$1 AND archived_at IS NULL FOR UPDATE")
            .bind(project_id).fetch_optional(&mut *tx).await?;
        if active.is_none() { tx.rollback().await?; return Ok(None); }
        let current = sqlx::query_scalar::<_, i32>("SELECT COALESCE(MAX(version),0) FROM project_outline_versions WHERE project_id=$1")
            .bind(project_id).fetch_one(&mut *tx).await?;
        if version != current { tx.rollback().await?; return Ok(None); }
        let row = sqlx::query_as::<_, ProjectOutlineVersion>(
            "UPDATE project_outline_versions SET content=$3,updated_at=NOW()
             WHERE project_id=$1 AND version=$2
             RETURNING project_id,version,content,created_at,updated_at"
        ).bind(project_id).bind(version).bind(content).fetch_optional(&mut *tx).await?;
        if let Some(ref version_row) = row {
            sqlx::query("UPDATE projects SET outline=$2,updated_at=NOW() WHERE id=$1")
                .bind(project_id).bind(&version_row.content).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(row)
    }
}
