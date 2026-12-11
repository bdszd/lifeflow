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
    if input.title.trim().is_empty() {
        return Err(AppError::bad_request(
            "invalid_title",
            "activity title must not be empty",
        ));
    }

    if !validate_time_range(input.start_at.as_ref(), input.end_at.as_ref()) {
        return Err(AppError::bad_request(
            "invalid_time_range",
            "end_at must not be earlier than start_at",
        ));
    }

    let row = ActivityRepository::new(state.database)
        .create(input)
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
