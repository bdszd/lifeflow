use axum::{extract::{Path, State}, http::StatusCode, Json};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::management::{
        model::{ManagementDailyRecord, SaveManagementDailyRecord},
        repository::ManagementRepository,
    },
    state::AppState,
};

pub async fn save(
    State(state): State<AppState>,
    Path((project_id, date)): Path<(Uuid, NaiveDate)>,
    Json(input): Json<SaveManagementDailyRecord>,
) -> Result<(StatusCode, Json<ApiResponse<ManagementDailyRecord>>), AppError> {
    if input.elements.len() > 200 {
        return Err(AppError::bad_request(
            "too_many_management_elements",
            "a daily record cannot contain more than 200 elements",
        ));
    }

    let row = ManagementRepository::new(state.database)
        .save(project_id, date, input)
        .await?
        .ok_or_else(|| AppError::not_found("project_not_found", "project does not exist"))?;

    Ok((StatusCode::OK, Json(ApiResponse::new(row))))
}
