use axum::{extract::State, http::StatusCode, Json};
use crate::{error::AppError, modules::project::{model::{CreateProject, Project}, repository::ProjectRepository}, state::AppState};
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Project>>, AppError> {
    Ok(Json(ProjectRepository::new(state.db).list().await?))
}
pub async fn create(State(state): State<AppState>, Json(input): Json<CreateProject>) -> Result<(StatusCode, Json<Project>), AppError> {
    let project = ProjectRepository::new(state.db).create(input).await?;
    Ok((StatusCode::CREATED, Json(project)))
}
