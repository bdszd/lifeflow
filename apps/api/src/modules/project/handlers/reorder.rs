use axum::{extract::State, http::StatusCode, Json};

use crate::{
    error::AppError,
    modules::project::{model::ReorderProjects, repository::ProjectRepository},
    state::AppState,
};

pub async fn reorder(
    State(state): State<AppState>,
    Json(input): Json<ReorderProjects>,
) -> Result<StatusCode, AppError> {
    let unique: std::collections::HashSet<_> = input.project_ids.iter().copied().collect();
    if unique.len() != input.project_ids.len() {
        return Err(AppError::bad_request("duplicate_project_ids", "project_ids must not contain duplicates"));
    }
    let updated = ProjectRepository::new(state.database).reorder(input.project_ids).await?;
    if !updated {
        return Err(AppError::bad_request("invalid_project_order", "project_ids must contain every active project exactly once"));
    }
    Ok(StatusCode::NO_CONTENT)
}
