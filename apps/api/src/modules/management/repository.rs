use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::management::model::{ManagementDailyRecord, SaveManagementDailyRecord},
};
use sqlx::Error;

#[derive(Debug)]
pub enum SaveManagementResult {
    Saved(ManagementDailyRecord),
    Conflict,
    ProjectUnavailable,
}

#[derive(Clone)]
pub struct ManagementRepository {
    database: Database,
}

impl ManagementRepository {
    pub fn new(database: Database) -> Self { Self { database } }

    pub async fn get(&self, management_id: Uuid, project_id: Uuid, date: NaiveDate) -> Result<Option<ManagementDailyRecord>, Error> {
        sqlx::query_as::<_, ManagementDailyRecord>(
            "SELECT id, management_id, project_id, record_date, note, elements, summary, created_at, updated_at
             FROM management_daily_records
             WHERE management_id=$1 AND project_id=$2 AND record_date=$3"
        ).bind(management_id).bind(project_id).bind(date).fetch_optional(self.database.pool()).await
    }

    pub async fn list(&self, management_id: Uuid, project_id: Uuid, limit: i64, offset: i64) -> Result<Vec<ManagementDailyRecord>, Error> {
        sqlx::query_as::<_, ManagementDailyRecord>(
            "SELECT id, management_id, project_id, record_date, note, elements, summary, created_at, updated_at
             FROM management_daily_records
             WHERE management_id=$1 AND project_id=$2
             ORDER BY record_date DESC LIMIT $3 OFFSET $4"
        ).bind(management_id).bind(project_id).bind(limit).bind(offset).fetch_all(self.database.pool()).await
    }

    pub async fn save(&self, management_id: Uuid, project_id: Uuid, date: NaiveDate, input: SaveManagementDailyRecord) -> Result<SaveManagementResult, Error> {
        // Serialize management writes with Project archival/restoration. The
        // project row lock is held until the daily record is committed.
        let mut tx = self.database.pool().begin().await?;
        let active_project = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM projects
             WHERE id=$1 AND management_id=$2 AND archived_at IS NULL
             FOR UPDATE"
        )
        .bind(project_id)
        .bind(management_id)
        .fetch_optional(&mut *tx)
        .await?;

        if active_project.is_none() {
            tx.rollback().await?;
            return Ok(SaveManagementResult::ProjectUnavailable);
        }

        let row = sqlx::query_as::<_, ManagementDailyRecord>(
            "INSERT INTO management_daily_records
                (management_id, project_id, record_date, note, elements, summary)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (management_id, record_date)
             DO UPDATE SET
                note=EXCLUDED.note,
                elements=EXCLUDED.elements,
                summary=EXCLUDED.summary,
                updated_at=NOW()
             WHERE $7::timestamptz IS NOT NULL
               AND management_daily_records.updated_at = $7
             RETURNING id, management_id, project_id, record_date, note, elements, summary, created_at, updated_at"
        )
        .bind(management_id)
        .bind(project_id)
        .bind(date)
        .bind(input.note)
        .bind(input.elements)
        .bind(input.summary)
        .bind(input.expected_updated_at)
        .fetch_optional(&mut *tx)
        .await?;

        let Some(row) = row else {
            tx.rollback().await?;
            return Ok(SaveManagementResult::Conflict);
        };

        tx.commit().await?;
        Ok(SaveManagementResult::Saved(row))
    }
}
