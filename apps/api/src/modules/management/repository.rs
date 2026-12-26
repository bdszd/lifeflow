use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::management::model::{ManagementDailyRecord, SaveManagementDailyRecord},
};
use sqlx::Error;

#[derive(Clone)]
pub struct ManagementRepository {
    database: Database,
}

impl ManagementRepository {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub async fn get(
        &self,
        project_id: Uuid,
        date: NaiveDate,
    ) -> Result<Option<ManagementDailyRecord>, Error> {
        sqlx::query_as::<_, ManagementDailyRecord>(
            "SELECT id, project_id, record_date, note, elements, summary, created_at, updated_at
             FROM management_daily_records
             WHERE project_id = $1 AND record_date = $2",
        )
        .bind(project_id)
        .bind(date)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn list(
        &self,
        project_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ManagementDailyRecord>, Error> {
        sqlx::query_as::<_, ManagementDailyRecord>(
            "SELECT id, project_id, record_date, note, elements, summary, created_at, updated_at
             FROM management_daily_records
             WHERE project_id = $1
             ORDER BY record_date DESC
             LIMIT $2 OFFSET $3",
        )
        .bind(project_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(self.database.pool())
        .await
    }

    pub async fn save(
        &self,
        project_id: Uuid,
        date: NaiveDate,
        input: SaveManagementDailyRecord,
    ) -> Result<Option<ManagementDailyRecord>, Error> {
        sqlx::query_as::<_, ManagementDailyRecord>(
            "INSERT INTO management_daily_records
                (project_id, record_date, note, elements, summary)
             SELECT $1, $2, $3, $4, $5
             WHERE EXISTS (SELECT 1 FROM projects WHERE id = $1 AND archived_at IS NULL)
             ON CONFLICT (project_id, record_date)
             DO UPDATE SET
                note = EXCLUDED.note,
                elements = EXCLUDED.elements,
                summary = EXCLUDED.summary,
                updated_at = NOW()
             RETURNING id, project_id, record_date, note, elements, summary, created_at, updated_at",
        )
        .bind(project_id)
        .bind(date)
        .bind(input.note)
        .bind(input.elements)
        .bind(input.summary)
        .fetch_optional(self.database.pool())
        .await
    }
}
