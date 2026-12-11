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
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("invalid_name", "project name must not be empty"));
    }
    input.name = name.to_owned();
    let row = ProjectRepository::new(state.database).create(input).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
