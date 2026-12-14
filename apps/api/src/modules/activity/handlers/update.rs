use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::activity::{
        model::{validate_time_range, Activity, UpdateActivity},
        repository::ActivityRepository,
    },
    state::AppState,
};

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<UpdateActivity>,
) -> Result<Json<ApiResponse<Activity>>, AppError> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 300 {
        return Err(AppError::bad_request("invalid_title", "activity title must contain 1 to 300 characters"));
    }
    input.title = title.to_owned();

    input.note = input.note.map(|note| note.trim().to_owned()).filter(|note| !note.is_empty());
    if input.note.as_ref().is_some_and(|note| note.chars().count() > 20_000) {
        return Err(AppError::bad_request("invalid_note", "activity note must not exceed 20000 characters"));
    }

    if !validate_time_range(input.start_at.as_ref(), input.end_at.as_ref()) {
        return Err(AppError::bad_request(
            "invalid_time_range",
            "end_at must not be earlier than start_at",
        ));
    }

    let row = ActivityRepository::new(state.database)
        .update(id, input)
        .await?
        .ok_or_else(|| AppError::not_found(
            "activity_not_found_or_project_archived",
            "activity was not found or its project is archived",
        ))?;
    Ok(Json(ApiResponse::new(row)))
}
