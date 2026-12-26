use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct TimelineTag {
    pub id: Uuid,
    pub title: String,
    pub content: Option<String>,
    pub tagged_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTimelineTag {
    pub title: String,
    pub content: Option<String>,
    pub tagged_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTimelineTag {
    pub title: String,
    pub content: Option<String>,
    pub tagged_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ListTimelineTagsQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}
