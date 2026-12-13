use axum::{extract::State, http::StatusCode, Json};

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::mark::{
        model::{CreateMark, Mark},
        repository::MarkRepository,
    },
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(mut input): Json<CreateMark>,
) -> Result<(StatusCode, Json<ApiResponse<Mark>>), AppError> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 300 {
        return Err(AppError::bad_request(
            "invalid_title",
            "mark title must contain 1 to 300 characters",
        ));
    }
    input.title = title.to_owned();

    let row = MarkRepository::new(state.database)
        .create(input)
        .await?
        .ok_or_else(|| {
            AppError::not_found(
                "project_or_activity_not_found",
                "project must exist and be active; linked activity must belong to that project and not be deleted",
            )
        })?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
