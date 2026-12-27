use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct ManagementDailyRecord {
    pub id: Uuid,
    pub management_id: Uuid,
    pub project_id: Uuid,
    pub record_date: NaiveDate,
    pub note: String,
    pub elements: Vec<String>,
    pub summary: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SaveManagementDailyRecord {
    // Version observed by the client; None means no record existed when editing began.
    #[serde(default)]
    pub expected_updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub elements: Vec<String>,
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Deserialize)]
pub struct ListManagementDailyRecordsQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
}
