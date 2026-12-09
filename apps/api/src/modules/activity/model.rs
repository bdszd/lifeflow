use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct Activity {
    pub id: Uuid, pub project_id: Option<Uuid>, pub title: String, pub content: Option<String>,
    pub start_at: Option<DateTime<Utc>>, pub end_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateActivity {
    pub project_id: Option<Uuid>, pub title: String, pub content: Option<String>,
    pub start_at: Option<DateTime<Utc>>, pub end_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ListActivitiesQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
    pub project_id: Option<Uuid>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}
