use axum::{extract::{Path, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::activity::{model::Activity, repository::ActivityRepository},
    state::AppState,
};

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Activity>>, AppError> {
    let row = ActivityRepository::new(state.database)
        .soft_delete(id)
        .await?
        .ok_or_else(|| AppError::not_found(
            "activity_not_found_or_project_archived",
            "activity was not found or its project is archived",
        ))?;
    Ok(Json(ApiResponse::new(row)))
}
