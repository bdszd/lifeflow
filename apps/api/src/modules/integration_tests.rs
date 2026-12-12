//! PostgreSQL repository smoke test.
//! Set TEST_DATABASE_URL to run it; without that variable it is skipped.

use crate::{
    infrastructure::database::Database,
    modules::{
        activity::{model::{CreateActivity, UpdateActivity}, repository::ActivityRepository},
        mark::{model::{CreateMark, UpdateMark}, repository::MarkRepository},
        project::{model::{CreateProject, CreateTag}, repository::ProjectRepository},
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
    let projects = ProjectRepository::new(database.clone());
    let tag = projects.create_tag(CreateTag { name: format!("repository-test-tag-{suffix}") }).await.unwrap();
    let project = projects
        .create(CreateProject {
            name: format!("repository-test-{suffix}"),
            description: None,
            outline: None,
            tags: vec![tag.id],
        })
        .await
        .unwrap();

    assert_eq!(project.tags, vec![tag.id]);
    let fetched = projects.get(project.id).await.unwrap().unwrap();
    assert_eq!(fetched.tags, vec![tag.id]);

    let activity = ActivityRepository::new(database.clone())
        .create(CreateActivity {
            project_id: Some(project.id),
            title: "repository round trip".into(),
            content: None,
            start_at: Some(Utc::now()),
            end_at: None,
        })
        .await
        .unwrap()
        .expect("active project should accept an Activity");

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

    // Prepare deleted records too: restoring them must remain blocked while
    // their owning project is archived.
    let deleted_activity = ActivityRepository::new(database.clone())
        .create(CreateActivity {
            project_id: Some(project.id),
            title: "deleted activity".into(),
            content: None,
            start_at: None,
            end_at: None,
        }).await.unwrap().unwrap();
    let deleted_mark = MarkRepository::new(database.clone())
        .create(CreateMark {
            project_id: project.id,
            activity_id: None,
            title: "deleted milestone".into(),
            content: None,
            marked_at: None,
        }).await.unwrap().unwrap();
    assert!(ActivityRepository::new(database.clone()).soft_delete(deleted_activity.id).await.unwrap().is_some());
    assert!(MarkRepository::new(database.clone()).soft_delete(deleted_mark.id).await.unwrap().is_some());

    // Archiving changes management state, not historical data or associations.
    let archived = projects.set_archived(project.id, true).await.unwrap().unwrap();
    assert!(archived.archived_at.is_some());
    assert!(ActivityRepository::new(database.clone())
        .get(activity.id).await.unwrap().is_some());
    assert_eq!(
        MarkRepository::new(database.clone())
            .list(Some(project.id), false, 100, 0).await.unwrap().len(),
        1
    );
    let activities_repo = ActivityRepository::new(database.clone());
    let marks_repo = MarkRepository::new(database.clone());
    assert!(activities_repo.create(CreateActivity {
        project_id: Some(project.id),
        title: "must not be created in archived project".into(),
        content: None,
        start_at: None,
        end_at: None,
    }).await.unwrap().is_none());
    assert!(activities_repo.update(activity.id, UpdateActivity {
        title: "must not be editable while archived".into(),
        content: None,
        start_at: None,
        end_at: None,
    }).await.unwrap().is_none());
    assert!(activities_repo.soft_delete(activity.id).await.unwrap().is_none());
    assert!(activities_repo.restore(deleted_activity.id).await.unwrap().is_none());
    assert!(marks_repo.update(mark.id, UpdateMark {
        title: "must not be editable while archived".into(),
        content: None,
        marked_at: None,
    }).await.unwrap().is_none());
    assert!(marks_repo.soft_delete(mark.id).await.unwrap().is_none());
    assert!(marks_repo.restore(deleted_mark.id).await.unwrap().is_none());

    let restored = projects.set_archived(project.id, false).await.unwrap().unwrap();
    assert!(restored.archived_at.is_none());
    assert!(activities_repo.restore(deleted_activity.id).await.unwrap().is_some());
    assert!(marks_repo.restore(deleted_mark.id).await.unwrap().is_some());

    // Project deletion sets the Activity's project_id to NULL, so remove
    // the Activity explicitly to keep the shared test database clean.
    sqlx::query("DELETE FROM activities WHERE id = ANY($1)")
        .bind(vec![activity.id, deleted_activity.id])
        .execute(database.pool())
        .await
        .unwrap();

    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
    projects.delete_tag(tag.id).await.unwrap();
}


#[tokio::test]
async fn auth_repository_session_lifecycle() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL auth test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 2).await.unwrap();
    database.migrate().await.unwrap();

    use crate::modules::auth::repository::AuthRepository;
    let repository = AuthRepository::new(database.clone());
    let username = format!("auth-test-{}", Uuid::new_v4());

    repository.create_initial_user(&username, "test-password-long-enough").await.unwrap();
    let (user_id, password_hash, active) = repository.find_user(&username).await.unwrap().unwrap();
    assert!(active);
    assert!(!password_hash.is_empty());

    let token_hash = format!("test-token-{}", Uuid::new_v4());
    repository.create_session(user_id, &token_hash, 1).await.unwrap();
    assert!(repository.is_session_valid(&token_hash).await.unwrap());
    assert_eq!(
        repository.find_user_for_session(&token_hash).await.unwrap().unwrap().1,
        username
    );

    let second_token = format!("test-token-{}", Uuid::new_v4());
    repository.create_session(user_id, &second_token, 1).await.unwrap();

    let new_password_hash = {
        use argon2::{password_hash::{rand_core::OsRng, SaltString}, Argon2, PasswordHasher};
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default().hash_password(b"another-long-test-password", &salt).unwrap().to_string()
    };
    repository.change_password(user_id, &new_password_hash).await.unwrap();
    assert!(!repository.is_session_valid(&token_hash).await.unwrap());
    assert!(!repository.is_session_valid(&second_token).await.unwrap());

    use argon2::{Argon2, PasswordHash, PasswordVerifier};
    let parsed = PasswordHash::new(&new_password_hash).unwrap();
    assert!(Argon2::default().verify_password(b"another-long-test-password", &parsed).is_ok());

    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(database.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn migration_bookkeeping_table_is_revoked_from_runtime_role() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping migration privilege test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 2).await.unwrap();
    database.migrate().await.unwrap();

    // CI's disposable PostgreSQL service runs this test as its database
    // superuser. Never run this test against a shared or production database.
    sqlx::query("DROP ROLE IF EXISTS lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();
    sqlx::query("CREATE ROLE lifeflow_app NOLOGIN")
        .execute(database.pool())
        .await
        .unwrap();

    sqlx::query("GRANT ALL PRIVILEGES ON TABLE public._sqlx_migrations TO lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();

    // A second migration pass exercises the same post-migration privilege
    // cleanup used during API startup, even when no migrations are pending.
    database.migrate().await.unwrap();

    let can_read: bool = sqlx::query_scalar(
        "SELECT has_table_privilege('lifeflow_app', 'public._sqlx_migrations', 'SELECT')",
    )
    .fetch_one(database.pool())
    .await
    .unwrap();
    let can_write: bool = sqlx::query_scalar(
        "SELECT has_table_privilege('lifeflow_app', 'public._sqlx_migrations', 'INSERT')",
    )
    .fetch_one(database.pool())
    .await
    .unwrap();

    sqlx::query("DROP ROLE lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();

    assert!(!can_read, "runtime role must not read SQLx migration metadata");
    assert!(!can_write, "runtime role must not modify SQLx migration metadata");
}

