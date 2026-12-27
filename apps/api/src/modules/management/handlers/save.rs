use axum::{extract::{Path,State},http::StatusCode,Json};
use chrono::NaiveDate;
use uuid::Uuid;
use crate::{common::response::ApiResponse,error::AppError,modules::management::{model::{ManagementDailyRecord,SaveManagementDailyRecord},repository::{ManagementRepository,SaveManagementResult}},state::AppState};

pub async fn save(State(state): State<AppState>,Path((management_id,project_id,date)): Path<(Uuid,Uuid,NaiveDate)>,Json(input): Json<SaveManagementDailyRecord>) -> Result<(StatusCode,Json<ApiResponse<ManagementDailyRecord>>),AppError> {
    if input.elements.len()>200 { return Err(AppError::bad_request("too_many_management_elements","a daily record cannot contain more than 200 elements")); }
    let result=ManagementRepository::new(state.database).save(management_id,project_id,date,input).await?;
    let row=match result {
        SaveManagementResult::Saved(row) => row,
        SaveManagementResult::Conflict => return Err(AppError::conflict(
            "management_record_conflict",
            "this daily record was changed elsewhere; reload it before saving again"
        )),
        SaveManagementResult::ProjectUnavailable => return Err(AppError::not_found(
            "project_management_not_found",
            "project or its management page was not found, or project is archived"
        )),
    };
    Ok((StatusCode::OK,Json(ApiResponse::new(row))))
}
