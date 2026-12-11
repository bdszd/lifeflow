use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::mark::{model::Mark, repository::MarkRepository},
    state::AppState,
};

pub async fn restore(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Mark>>, AppError> {
    let row = MarkRepository::new(state.database)
        .restore(id)
        .await?
        .ok_or_else(|| AppError::not_found(
            "mark_not_found_or_project_archived",
            "Mark was not found or its project is archived",
        ))?;
    Ok(Json(ApiResponse::new(row)))
}
