use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct Mark {
    pub id: Uuid,
    pub project_id: Uuid,
    pub activity_id: Option<Uuid>,
    pub title: String,
    pub content: Option<String>,
    pub marked_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMark {
    pub project_id: Uuid,
    pub activity_id: Option<Uuid>,
    pub title: String,
    pub content: Option<String>,
    pub marked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMark {
    pub title: String,
    pub content: Option<String>,
    pub marked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ListMarksQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
    pub project_id: Option<Uuid>,
    pub include_deleted: Option<bool>,
}
