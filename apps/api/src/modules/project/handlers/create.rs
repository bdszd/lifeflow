use axum::{extract::State, http::StatusCode, Json};

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{model::{CreateProject, Project}, repository::ProjectRepository},
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(mut input): Json<CreateProject>,
) -> Result<(StatusCode, Json<ApiResponse<Project>>), AppError> {
    super::validate_unique_tag_ids(&input.tags)?;
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(AppError::bad_request("invalid_name", "project name must contain 1 to 200 characters"));
    }
    input.name = name.to_owned();
    let row = ProjectRepository::new(state.database)
        .create(input)
        .await
        .map_err(super::map_tag_reference_error)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
