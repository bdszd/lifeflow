use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    common::response::{ApiResponse, ListResponse},
    common::pagination::PageQuery,
    error::AppError,
    state::AppState,
};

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
    pub page: PageQuery,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", axum::routing::put(update).delete(delete))
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListTimelineTagsQuery>,
) -> Result<Json<ListResponse<TimelineTag>>, AppError> {
    let (limit, offset) = query.page.normalized()?;
    if let (Some(from), Some(to)) = (&query.from, &query.to)
        && from > to
    {
        return Err(AppError::bad_request("invalid_time_range", "from must not be later than to"));
    }
    let rows = sqlx::query_as::<_, TimelineTag>(
        "SELECT id,title,content,tagged_at,created_at,updated_at
         FROM timeline_tags
         WHERE ($1::timestamptz IS NULL OR tagged_at >= $1)
           AND ($2::timestamptz IS NULL OR tagged_at < $2)
         ORDER BY tagged_at ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(query.from)
    .bind(query.to)
    .bind(limit)
    .bind(offset)
    .fetch_all(state.database.pool())
    .await?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}

async fn create(
    State(state): State<AppState>,
    Json(mut input): Json<CreateTimelineTag>,
) -> Result<(StatusCode, Json<ApiResponse<TimelineTag>>), AppError> {
    input.title = input.title.trim().to_owned();
    if input.title.is_empty() || input.title.chars().count() > 200 {
        return Err(AppError::bad_request("invalid_title", "tag title must contain 1 to 200 characters"));
    }
    input.content = input.content.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    if input.content.as_ref().is_some_and(|value| value.chars().count() > 20000) {
        return Err(AppError::bad_request("invalid_content", "tag content must not exceed 20000 characters"));
    }
    let row = sqlx::query_as::<_, TimelineTag>(
        "INSERT INTO timeline_tags(title,content,tagged_at)
         VALUES($1,$2,$3)
         RETURNING id,title,content,tagged_at,created_at,updated_at",
    )
    .bind(input.title)
    .bind(input.content)
    .bind(input.tagged_at)
    .fetch_one(state.database.pool())
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<UpdateTimelineTag>,
) -> Result<Json<ApiResponse<TimelineTag>>, AppError> {
    input.title = input.title.trim().to_owned();
    if input.title.is_empty() || input.title.chars().count() > 200 {
        return Err(AppError::bad_request("invalid_title", "tag title must contain 1 to 200 characters"));
    }
    input.content = input.content.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    if input.content.as_ref().is_some_and(|value| value.chars().count() > 20000) {
        return Err(AppError::bad_request("invalid_content", "tag content must not exceed 20000 characters"));
    }
    let row = sqlx::query_as::<_, TimelineTag>(
        "UPDATE timeline_tags SET title=$2,content=$3,tagged_at=$4,updated_at=NOW()
         WHERE id=$1
         RETURNING id,title,content,tagged_at,created_at,updated_at",
    )
    .bind(id)
    .bind(input.title)
    .bind(input.content)
    .bind(input.tagged_at)
    .fetch_optional(state.database.pool())
    .await?
    .ok_or_else(|| AppError::not_found("timeline_tag_not_found", "timeline tag was not found"))?;
    Ok(Json(ApiResponse::new(row)))
}

async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM timeline_tags WHERE id=$1")
        .bind(id)
        .execute(state.database.pool())
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::not_found("timeline_tag_not_found", "timeline tag was not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}
