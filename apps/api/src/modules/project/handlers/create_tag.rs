use axum::{extract::State, http::StatusCode, Json};

use crate::{
    common::response::ApiResponse,
    error::AppError,
    modules::project::{
        model::{CreateTag, Tag},
        repository::ProjectRepository,
    },
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(mut input): Json<CreateTag>,
) -> Result<(StatusCode, Json<ApiResponse<Tag>>), AppError> {
    input.name = input.name.trim().to_owned();
    if input.name.is_empty() || input.name.chars().count() > 80 {
        return Err(AppError::bad_request(
            "invalid_tag_name",
            "tag name must contain 1 to 80 characters",
        ));
    }

    let row = match ProjectRepository::new(state.database).create_tag(input).await {
        Ok(row) => row,
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
            return Err(AppError::conflict(
                "tag_already_exists",
                "a tag with this name already exists",
            ));
        }
        Err(error) => return Err(error.into()),
    };

    Ok((StatusCode::CREATED, Json(ApiResponse::new(row))))
}
