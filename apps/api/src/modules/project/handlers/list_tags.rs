use axum::{extract::State, Json};

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::project::{model::Tag, repository::ProjectRepository},
    state::AppState,
};

pub async fn list(State(state): State<AppState>) -> Result<Json<ListResponse<Tag>>, AppError> {
    let rows = ProjectRepository::new(state.database).list_tags().await?;
    let count = rows.len() as i64;
    Ok(Json(ListResponse::new(rows, count, 0)))
}
