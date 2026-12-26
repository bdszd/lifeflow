use axum::{extract::{Path, State}, Json};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::management::{model::ManagementDailyRecord, repository::ManagementRepository},
    state::AppState,
};

pub async fn get(
    State(state): State<AppState>,
    Path((project_id, date)): Path<(Uuid, NaiveDate)>,
) -> Result<Json<ApiResponse<Option<ManagementDailyRecord>>>, AppError> {
    let row = ManagementRepository::new(state.database)
        .get(project_id, date)
        .await?;
    Ok(Json(ApiResponse::new(row)))
}
