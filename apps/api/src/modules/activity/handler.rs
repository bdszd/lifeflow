use axum::{extract::State, http::StatusCode, Json};
use crate::{error::AppError, modules::activity::{model::{Activity, CreateActivity}, repository::ActivityRepository}, state::AppState};
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Activity>>, AppError> {
 Ok(Json(ActivityRepository::new(state.db).list().await?))
}
pub async fn create(State(state): State<AppState>, Json(input): Json<CreateActivity>) -> Result<(StatusCode, Json<Activity>), AppError> {
 if let (Some(start),Some(end))=(&input.start_at,&input.end_at) {
  if end < start { return Err(AppError::BadRequest("end_at must not be earlier than start_at".into())); }
 }
 let row=ActivityRepository::new(state.db).create(input).await?;
 Ok((StatusCode::CREATED,Json(row)))
}
