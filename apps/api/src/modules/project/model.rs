use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct Project {
    pub id: Uuid,
    pub management_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub outline: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub sort_order: i64,
    pub tags: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ListProjectsQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
    #[serde(default)]
    pub include_archived: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateProject {
    pub name: String,
    pub description: Option<String>,
    pub outline: Option<String>,
    #[serde(default)]
    pub tags: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProject {
    pub name: String,
    pub description: Option<String>,
    pub outline: Option<String>,
    #[serde(default)]
    pub tags: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ReorderProjects {
    pub project_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTag {
    pub name: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProjectOutlineVersion {
    pub project_id: Uuid,
    pub version: i32,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectOutlineVersion {
    pub content: String,
}
