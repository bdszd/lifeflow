use axum::{extract::State, http::StatusCode, Json, Query};
use crate::{
    common::response::{ApiResponse, ListResponse},
    error::AppError,
    modules::project::{model::{CreateProject, ListProjectsQuery, Project}, repository::ProjectRepository},
    state::AppState,
};

pub async fn list(State(state): State<AppState>, Query(query): Query<ListProjectsQuery>)
    -> Result<Json<ListResponse<Project>>, AppError> {
    let (limit, offset) = query.page.normalized()?;
    let rows = ProjectRepository::new(state.database).list(query.include_archived, limit, offset).await?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}

pub async fn create(State(state): State<AppState>, Json(input): Json<CreateProject>)
    -> Result<(StatusCode, Json<ApiResponse<Project>>), AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError::bad_request("invalid_name", "project name must not be empty"));
    }
    let row = ProjectRepository::new(state.database).create(input).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
