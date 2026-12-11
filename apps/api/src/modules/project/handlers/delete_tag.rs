use axum::{extract::{Path, State}, http::StatusCode};
use uuid::Uuid;
use crate::{error::AppError, modules::project::repository::ProjectRepository, state::AppState};

pub async fn delete(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<StatusCode, AppError> {
    if !ProjectRepository::new(state.database).delete_tag(id).await? {
        return Err(AppError::not_found("tag_not_found", "tag was not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}
