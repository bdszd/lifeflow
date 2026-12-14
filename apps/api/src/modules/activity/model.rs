use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct Activity {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub content: Option<String>,
    pub note: Option<String>,
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateActivity {
    pub project_id: Option<Uuid>,
    pub title: String,
    pub content: Option<String>,
    pub note: Option<String>,
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateActivity {
    pub title: String,
    pub content: Option<String>,
    pub note: Option<String>,
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ListActivitiesQuery {
    #[serde(flatten)]
    pub page: crate::common::pagination::PageQuery,
    pub project_id: Option<Uuid>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub include_deleted: Option<bool>,
}

pub fn validate_time_range(start: Option<&DateTime<Utc>>, end: Option<&DateTime<Utc>>) -> bool {
    match (start, end) {
        (Some(start), Some(end)) => end >= start,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn accepts_missing_or_ordered_times() {
        let start = Utc.with_ymd_and_hms(2026, 12, 10, 9, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 10, 10, 0, 0).unwrap();
        assert!(validate_time_range(None, None));
        assert!(validate_time_range(Some(&start), None));
        assert!(validate_time_range(Some(&start), Some(&end)));
    }

    #[test]
    fn rejects_end_before_start() {
        let start = Utc.with_ymd_and_hms(2026, 12, 10, 10, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 10, 9, 0, 0).unwrap();
        assert!(!validate_time_range(Some(&start), Some(&end)));
    }
}
