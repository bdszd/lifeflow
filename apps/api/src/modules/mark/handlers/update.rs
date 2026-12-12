use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::mark::{model::{Mark, UpdateMark}, repository::MarkRepository},
    state::AppState,
};

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<UpdateMark>,
) -> Result<Json<ApiResponse<Mark>>, AppError> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 300 {
        return Err(AppError::bad_request("invalid_title", "mark title must contain 1 to 300 characters"));
    }
    input.title = title.to_owned();

    let row = MarkRepository::new(state.database)
        .update(id, input)
        .await?
        .ok_or_else(|| AppError::not_found(
            "mark_not_found_or_project_archived",
            "Mark was not found or its project is archived",
        ))?;

    Ok(Json(ApiResponse::new(row)))
}
