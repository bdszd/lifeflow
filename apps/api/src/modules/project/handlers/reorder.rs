use axum::{extract::State, Json};
use crate::{error::AppError, modules::project::{model::ReorderProjects, repository::ProjectRepository}, state::AppState};

pub async fn reorder(State(state): State<AppState>, Json(input): Json<ReorderProjects>) -> Result<axum::http::StatusCode, AppError> {
    let unique: std::collections::HashSet<_> = input.project_ids.iter().collect();
    if unique.len() != input.project_ids.len() {
        return Err(AppError::bad_request("duplicate_project_ids", "project_ids must not contain duplicates"));
    }
    ProjectRepository::new(state.database).reorder(input.project_ids).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
