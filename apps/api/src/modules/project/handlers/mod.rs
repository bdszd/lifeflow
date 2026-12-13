pub mod archive;
pub mod create;
pub mod get;
pub mod list;
pub mod restore;
pub mod update;

pub mod list_outline_versions;
pub mod create_outline_version;
pub mod update_outline_version;

pub mod reorder;
pub mod list_tags;
pub mod create_tag;
pub mod delete_tag;

use std::collections::HashSet;
use uuid::Uuid;

use crate::error::AppError;

pub fn map_tag_reference_error(error: sqlx::Error) -> AppError {
    match &error {
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23503")
                && database_error.constraint() == Some("project_tags_tag_id_fkey") =>
        {
            AppError::bad_request(
                "invalid_tag_ids",
                "one or more project tag IDs do not exist",
            )
        }
        _ => error.into(),
    }
}

pub fn validate_unique_tag_ids(tag_ids: &[Uuid]) -> Result<(), AppError> {
    let mut seen = HashSet::with_capacity(tag_ids.len());
    if tag_ids.iter().any(|tag_id| !seen.insert(*tag_id)) {
        return Err(AppError::bad_request(
            "duplicate_tag_ids",
            "a project cannot contain the same tag more than once",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod validation_tests {
    use super::validate_unique_tag_ids;
    use uuid::Uuid;

    #[test]
    fn tag_ids_must_be_unique() {
        let tag_id = Uuid::new_v4();
        assert!(validate_unique_tag_ids(&[tag_id, Uuid::new_v4()]).is_ok());
        assert!(validate_unique_tag_ids(&[tag_id, tag_id]).is_err());
        assert!(validate_unique_tag_ids(&[]).is_ok());
    }
}
