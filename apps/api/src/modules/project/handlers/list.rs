use axum::{extract::{Query, State}, Json};

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::project::{model::{ListProjectsQuery, Project}, repository::ProjectRepository},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListProjectsQuery>,
) -> Result<Json<ListResponse<Project>>, AppError> {
    let (limit, offset) = query.page.normalized()?;
    let rows = ProjectRepository::new(state.database)
        .list(query.include_archived, limit, offset)
        .await?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}
