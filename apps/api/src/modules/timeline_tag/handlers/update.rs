use axum::{extract::{Path, State}, Json};
use uuid::Uuid;
use crate::{common::response::ApiResponse, error::AppError, modules::timeline_tag::{model::{TimelineTag, UpdateTimelineTag}, repository::TimelineTagRepository}, state::AppState};

pub async fn update(State(state): State<AppState>, Path(id): Path<Uuid>, Json(mut input): Json<UpdateTimelineTag>) -> Result<Json<ApiResponse<TimelineTag>>, AppError> {
    input.title = input.title.trim().to_owned();
    if input.title.is_empty() || input.title.chars().count() > 200 { return Err(AppError::bad_request("invalid_title", "tag title must contain 1 to 200 characters")); }
    input.content = input.content.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    if input.content.as_ref().is_some_and(|value| value.chars().count() > 20000) { return Err(AppError::bad_request("invalid_content", "tag content must not exceed 20000 characters")); }
    let row = TimelineTagRepository::new(state.database).update(id, input).await?.ok_or_else(|| AppError::not_found("timeline_tag_not_found", "timeline tag was not found"))?;
    Ok(Json(ApiResponse::new(row)))
}
