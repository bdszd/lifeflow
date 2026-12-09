use axum::{extract::State,http::StatusCode,Json};
use crate::{error::AppError,modules::mark::{model::{CreateMark,Mark},repository::MarkRepository},state::AppState};
pub async fn list(State(state):State<AppState>)->Result<Json<Vec<Mark>>,AppError>{
 Ok(Json(MarkRepository::new(state.db).list().await?))
}
pub async fn create(State(state):State<AppState>,Json(input):Json<CreateMark>)->Result<(StatusCode,Json<Mark>),AppError>{
 let row=MarkRepository::new(state.db).create(input).await?;
 Ok((StatusCode::CREATED,Json(row)))
}
