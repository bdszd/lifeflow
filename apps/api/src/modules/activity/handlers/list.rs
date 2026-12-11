use axum::{extract::{Query, State}, Json};

use crate::{
    common::response::ListResponse,
    error::AppError,
    modules::activity::{
        model::{Activity, ListActivitiesQuery},
        repository::ActivityRepository,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListActivitiesQuery>,
) -> Result<Json<ListResponse<Activity>>, AppError> {
    let (limit, offset) = query.page.normalized()?;

    if let (Some(from), Some(to)) = (&query.from, &query.to) {
        if from > to {
            return Err(AppError::bad_request(
                "invalid_time_range",
                "from must not be later than to",
            ));
        }
    }

    let rows = ActivityRepository::new(state.database)
        .list(
            query.project_id,
            query.from,
            query.to,
            query.include_deleted.unwrap_or(false),
            limit,
            offset,
        )
        .await?;

    Ok(Json(ListResponse::new(rows, limit, offset)))
}
