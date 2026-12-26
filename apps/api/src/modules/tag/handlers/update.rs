use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::tag::{
        model::{TimelineTag, UpdateTimelineTag},
        repository::TimelineTagRepository,
    },
    state::AppState,
};

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<UpdateTimelineTag>,
) -> Result<Json<ApiResponse<TimelineTag>>, AppError> {
    input.title = input.title.trim().to_owned();
    if input.title.is_empty() || input.title.chars().count() > 200 {
        return Err(AppError::bad_request(
            "invalid_tag_title",
            "tag title must contain 1 to 200 characters",
        ));
    }

    let row = TimelineTagRepository::new(state.database)
        .update(id, input)
        .await?
        .ok_or_else(|| AppError::not_found(
            "timeline_tag_not_found",
            "timeline tag was not found",
        ))?;

    Ok(Json(ApiResponse::new(row)))
}
