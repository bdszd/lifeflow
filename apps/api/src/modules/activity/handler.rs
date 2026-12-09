use axum::{extract::State, http::StatusCode, Json, response::Response, Query};
use crate::{
    common::response::{ApiResponse, ListResponse},
    error::AppError,
    modules::activity::{model::{Activity, CreateActivity, ListActivitiesQuery}, repository::ActivityRepository},
    state::AppState,
};

pub async fn list(State(state): State<AppState>, Query(query): Query<ListActivitiesQuery>)
    -> Result<Json<ListResponse<Activity>>, Response> {
    let (limit, offset) = query.page.normalized()?;
    if let (Some(from), Some(to)) = (&query.from, &query.to) {
        if from > to {
            return Err(AppError::bad_request("invalid_time_range", "from must not be later than to").into_response());
        }
    }
    let rows = ActivityRepository::new(state.database)
        .list(query.project_id, query.from, query.to, limit, offset).await
        .map_err(|e| AppError::from(e).into_response())?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}

pub async fn create(State(state): State<AppState>, Json(input): Json<CreateActivity>)
    -> Result<(StatusCode, Json<ApiResponse<Activity>>), AppError> {
    if input.title.trim().is_empty() {
        return Err(AppError::bad_request("invalid_title", "activity title must not be empty"));
    }
    if let (Some(start), Some(end)) = (&input.start_at, &input.end_at) {
        if end < start {
            return Err(AppError::bad_request("invalid_time_range", "end_at must not be earlier than start_at"));
        }
    }
    let row = ActivityRepository::new(state.database).create(input).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
