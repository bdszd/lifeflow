use axum::{extract::{Path, State}, Json};
use chrono::NaiveDate;
use uuid::Uuid;
use crate::{common::response::ApiResponse,error::AppError,modules::management::{model::ManagementDailyRecord,repository::ManagementRepository},state::AppState};

pub async fn get(State(state): State<AppState>, Path((management_id, project_id, date)): Path<(Uuid, Uuid, NaiveDate)>) -> Result<Json<ApiResponse<Option<ManagementDailyRecord>>>, AppError> {
    let row=ManagementRepository::new(state.database).get(management_id,project_id,date).await?;
    Ok(Json(ApiResponse::new(row)))
}
