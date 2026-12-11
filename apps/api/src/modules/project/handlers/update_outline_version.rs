use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{model::{ProjectOutlineVersion, UpdateProjectOutlineVersion}, repository::ProjectRepository},
    state::AppState,
};

pub async fn update(
    State(state): State<AppState>,
    Path((project_id, version)): Path<(Uuid, i32)>,
    Json(input): Json<UpdateProjectOutlineVersion>,
) -> Result<Json<ApiResponse<ProjectOutlineVersion>>, AppError> {
    if version <= 0 {
        return Err(AppError::bad_request("invalid_version", "version must be positive"));
    }
    let row = ProjectRepository::new(state.database)
        .update_outline_version(project_id, version, input.content)
        .await?
        .ok_or_else(|| AppError::not_found("project_or_current_version_not_found", "project is archived or version is not the current version"))?;
    Ok(Json(ApiResponse::new(row)))
}
