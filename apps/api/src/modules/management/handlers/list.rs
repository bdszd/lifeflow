use axum::{extract::{Path, Query, State}, Json};
use uuid::Uuid;

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::management::{
        model::{ListManagementDailyRecordsQuery, ManagementDailyRecord},
        repository::ManagementRepository,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ListManagementDailyRecordsQuery>,
) -> Result<Json<ListResponse<ManagementDailyRecord>>, AppError> {
    let (limit, offset) = query.page.normalized()?;
    let rows = ManagementRepository::new(state.database)
        .list(project_id, limit, offset)
        .await?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}
