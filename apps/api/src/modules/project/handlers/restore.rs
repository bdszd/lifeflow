use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{model::Project, repository::ProjectRepository},
    state::AppState,
};

pub async fn restore(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Project>>, AppError> {
    let row = ProjectRepository::new(state.database)
        .set_archived(id, false)
        .await?
        .ok_or_else(|| AppError::not_found("project_not_found", "project was not found"))?;
    Ok(Json(ApiResponse::new(row)))
}
