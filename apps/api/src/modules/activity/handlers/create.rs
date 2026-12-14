use axum::{extract::State, http::StatusCode, Json};

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::activity::{
        model::{validate_time_range, Activity, CreateActivity},
        repository::ActivityRepository,
    },
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateActivity>,
) -> Result<(StatusCode, Json<ApiResponse<Activity>>), AppError> {
    let title = input.title.trim().to_owned();
    if title.is_empty() || title.chars().count() > 300 {
        return Err(AppError::bad_request(
            "invalid_title",
            "activity title must contain 1 to 300 characters",
        ));
    }
    let mut input = input;
    input.title = title;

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
        .create(input)
        .await?
        .ok_or_else(|| AppError::not_found(
            "project_not_found_or_archived",
            "project was not found or is archived",
        ))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
