use axum::{extract::{Path, State}, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::AppError,
    modules::tag::repository::TimelineTagRepository,
    state::AppState,
};

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    if !TimelineTagRepository::new(state.database).delete(id).await? {
        return Err(AppError::not_found(
            "timeline_tag_not_found",
            "timeline tag was not found",
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}
