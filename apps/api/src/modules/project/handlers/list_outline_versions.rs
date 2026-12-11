use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::project::{model::ProjectOutlineVersion, repository::ProjectRepository},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ListResponse<ProjectOutlineVersion>>, AppError> {
    let rows = ProjectRepository::new(state.database)
        .list_outline_versions(project_id)
        .await?;
    let count = rows.len() as i64;
    Ok(Json(ListResponse::new(rows, count, 0)))
}
