use axum::{extract::{Path, State}, http::StatusCode, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{model::ProjectOutlineVersion, repository::ProjectRepository},
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<(StatusCode, Json<ApiResponse<ProjectOutlineVersion>>), AppError> {
    let row = ProjectRepository::new(state.database)
        .create_outline_version(project_id)
        .await?
        .ok_or_else(|| AppError::not_found("project_not_found_or_archived", "project was not found or is archived"))?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
