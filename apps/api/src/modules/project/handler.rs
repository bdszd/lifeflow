use axum::{extract::State, http::StatusCode, Json, response::Response, Query};
use crate::{
    common::{pagination::PageQuery, response::{ApiResponse, ListResponse}},
    error::AppError,
    modules::project::{model::{CreateProject, Project}, repository::ProjectRepository},
    state::AppState,
};

pub async fn list(State(state): State<AppState>, Query(query): Query<PageQuery>)
    -> Result<Json<ListResponse<Project>>, Response> {
    let (limit, offset) = query.normalized()?;
    let rows = ProjectRepository::new(state.database).list(limit, offset).await
        .map_err(AppError::from)?;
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
