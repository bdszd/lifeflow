use axum::{extract::State, http::StatusCode, Json, response::Response, Query};
use crate::{
    common::response::{ApiResponse, ListResponse},
    error::AppError,
    modules::mark::{model::{CreateMark, ListMarksQuery, Mark}, repository::MarkRepository},
    state::AppState,
};

pub async fn list(State(state): State<AppState>, Query(query): Query<ListMarksQuery>)
    -> Result<Json<ListResponse<Mark>>, Response> {
    let (limit, offset) = query.page.normalized()?;
    let rows = MarkRepository::new(state.database).list(query.project_id, limit, offset).await
        .map_err(|e| AppError::from(e).into_response())?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}

pub async fn create(State(state): State<AppState>, Json(input): Json<CreateMark>)
    -> Result<(StatusCode, Json<ApiResponse<Mark>>), AppError> {
    if input.title.trim().is_empty() {
        return Err(AppError::bad_request("invalid_title", "mark title must not be empty"));
    }
    let row = MarkRepository::new(state.database).create(input).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
