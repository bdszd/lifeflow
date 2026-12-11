//! PostgreSQL repository smoke test.
//! Set TEST_DATABASE_URL to run it; without that variable it is skipped.

use crate::{
    infrastructure::database::Database,
    modules::{
        activity::{model::CreateActivity, repository::ActivityRepository},
        mark::{model::CreateMark, repository::MarkRepository},
        project::{model::CreateProject, repository::ProjectRepository},
    },
};
use chrono::Utc;
use uuid::Uuid;

#[tokio::test]
async fn project_activity_mark_repositories_round_trip() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL repository test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 2).await.unwrap();
    database.migrate().await.unwrap();

    let suffix = Uuid::new_v4();
    let project = ProjectRepository::new(database.clone())
        .create(CreateProject {
            name: format!("repository-test-{suffix}"),
            description: None,
            outline: None,
        })
        .await
        .unwrap();

    let activity = ActivityRepository::new(database.clone())
        .create(CreateActivity {
            project_id: Some(project.id),
            title: "repository round trip".into(),
            content: None,
            start_at: Some(Utc::now()),
            end_at: None,
        })
        .await
        .unwrap();

    let mark = MarkRepository::new(database.clone())
        .create(CreateMark {
            project_id: project.id,
            activity_id: Some(activity.id),
            title: "repository test milestone".into(),
            content: None,
            marked_at: None,
        })
        .await
        .unwrap()
        .expect("valid project/activity should accept a Mark");

    assert_eq!(activity.project_id, Some(project.id));
    assert_eq!(mark.project_id, project.id);
    assert_eq!(mark.activity_id, Some(activity.id));

    // Project deletion sets the Activity's project_id to NULL, so remove
    // the Activity explicitly to keep the shared test database clean.
    sqlx::query("DELETE FROM activities WHERE id = $1")
        .bind(activity.id)
        .execute(database.pool())
        .await
        .unwrap();

    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
}
