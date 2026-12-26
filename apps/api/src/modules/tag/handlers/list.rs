use axum::{extract::{Query, State}, Json};

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::tag::{
        model::{ListTimelineTagsQuery, TimelineTag},
        repository::TimelineTagRepository,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListTimelineTagsQuery>,
) -> Result<Json<ListResponse<TimelineTag>>, AppError> {
    let (limit, offset) = query.page.normalized()?;

    if let (Some(from), Some(to)) = (&query.from, &query.to)
        && from >= to
    {
        return Err(AppError::bad_request(
            "invalid_time_range",
            "from must be earlier than to",
        ));
    }

    let rows = TimelineTagRepository::new(state.database)
        .list(query.from, query.to, limit, offset)
        .await?;

    Ok(Json(ListResponse::new(rows, limit, offset)))
}
