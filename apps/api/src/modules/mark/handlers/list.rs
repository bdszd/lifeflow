use axum::{extract::{Query, State}, Json};

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::mark::{
        model::{ListMarksQuery, Mark},
        repository::MarkRepository,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListMarksQuery>,
) -> Result<Json<ListResponse<Mark>>, AppError> {
    let (limit, offset) = query.page.normalized()?;
    let rows = MarkRepository::new(state.database)
        .list(query.project_id, query.include_deleted.unwrap_or(false), limit, offset)
        .await?;
    Ok(Json(ListResponse::new(rows, limit, offset)))
}
