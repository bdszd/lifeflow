use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{model::{Project, UpdateProject}, repository::ProjectRepository},
    state::AppState,
};

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<UpdateProject>,
) -> Result<Json<ApiResponse<Project>>, AppError> {
    super::validate_unique_tag_ids(&input.tags)?;
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(AppError::bad_request("invalid_name", "project name must contain 1 to 200 characters"));
    }
    input.name = name.to_owned();
    let row = ProjectRepository::new(state.database)
        .update(id, input)
        .await
        .map_err(super::map_tag_reference_error)?
        .ok_or_else(|| AppError::not_found("project_not_found_or_archived", "project was not found or is archived"))?;
    Ok(Json(ApiResponse::new(row)))
}
