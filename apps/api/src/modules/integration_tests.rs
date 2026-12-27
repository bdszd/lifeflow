//! PostgreSQL repository smoke test.
//! Set TEST_DATABASE_URL to run it; without that variable it is skipped.

use crate::{
    infrastructure::database::Database,
    modules::{
        activity::{model::{CreateActivity, UpdateActivity}, repository::ActivityRepository},
        mark::{model::{CreateMark, UpdateMark}, repository::MarkRepository},
        management::{model::SaveManagementDailyRecord, repository::ManagementRepository},
        project::{model::{CreateProject, CreateTag, UpdateProject}, repository::ProjectRepository},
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
    assert_ne!(project.management_id, Uuid::nil(), "every Project must receive a management identity");
    let fetched = projects.get(project.id).await.unwrap().unwrap();
    assert_eq!(fetched.tags, vec![tag.id]);
    assert_eq!(fetched.management_id, project.management_id);

    // Project edits must preserve the independently generated management identity.
    let updated_project = projects.update(project.id, UpdateProject {
        name: format!("repository-test-updated-{suffix}"),
        description: Some("updated description".into()),
        outline: Some("updated outline".into()),
        tags: vec![tag.id],
    }).await.unwrap().unwrap();
    assert_eq!(updated_project.management_id, project.management_id);

    // Each Project's management page is addressed by both IDs and date.
    let management = ManagementRepository::new(database.clone());
    let management_date = Utc::now().date_naive();
    let daily_record = match management.save(project.management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: None,
        note: "management identity round trip".into(),
        elements: vec!["first item".into()],
        summary: "daily summary".into(),
    }).await.unwrap() {
        crate::modules::management::repository::SaveManagementResult::Saved(row) => row,
        other => panic!("expected initial management insert, got {other:?}"),
    };
    assert_eq!(daily_record.management_id, project.management_id);
    assert_eq!(daily_record.project_id, project.id);

    // Re-saving the same project/day updates one row instead of duplicating it.
    let updated_daily_record = match management.save(project.management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: Some(daily_record.updated_at),
        note: "updated management note".into(),
        elements: vec!["first item".into(), "second item".into()],
        summary: "updated daily summary".into(),
    }).await.unwrap() {
        crate::modules::management::repository::SaveManagementResult::Saved(row) => row,
        other => panic!("expected versioned management update, got {other:?}"),
    };
    assert_eq!(updated_daily_record.id, daily_record.id);
    assert_eq!(updated_daily_record.note, "updated management note");
    let stale_write = management.save(project.management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: Some(daily_record.updated_at),
        note: "stale device must not overwrite".into(),
        elements: vec![],
        summary: "".into(),
    }).await.unwrap();
    assert!(matches!(stale_write, crate::modules::management::repository::SaveManagementResult::Conflict));
    assert_eq!(management.get(project.management_id, project.id, management_date).await.unwrap().unwrap().note, "updated management note");
    assert_eq!(management.list(project.management_id, project.id, 100, 0).await.unwrap().len(), 1);

    // A management ID from another page must not read or write this Project.
    let wrong_management_id = Uuid::new_v4();
    assert!(management.get(wrong_management_id, project.id, management_date).await.unwrap().is_none());
    assert!(matches!(management.save(wrong_management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: None,
        note: "wrong identity".into(),
        elements: vec![],
        summary: "".into(),
    }).await.unwrap(), crate::modules::management::repository::SaveManagementResult::ProjectUnavailable));

    let activity = ActivityRepository::new(database.clone())
        .create(CreateActivity {
            project_id: Some(project.id),
            title: "repository round trip".into(),
            content: None,
            note: None,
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
            note: None,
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

    // Recycle-bin queries must return only soft-deleted rows, never active records.
    let deleted_activities = ActivityRepository::new(database.clone())
        .list(Some(project.id), None, None, true, 100, 0).await.unwrap();
    assert_eq!(deleted_activities.len(), 1);
    assert_eq!(deleted_activities[0].id, deleted_activity.id);
    let active_activities = ActivityRepository::new(database.clone())
        .list(Some(project.id), None, None, false, 100, 0).await.unwrap();
    assert_eq!(active_activities.len(), 1);
    assert_eq!(active_activities[0].id, activity.id);

    let deleted_marks = MarkRepository::new(database.clone())
        .list(Some(project.id), true, 100, 0).await.unwrap();
    assert_eq!(deleted_marks.len(), 1);
    assert_eq!(deleted_marks[0].id, deleted_mark.id);
    let active_marks = MarkRepository::new(database.clone())
        .list(Some(project.id), false, 100, 0).await.unwrap();
    assert_eq!(active_marks.len(), 1);
    assert_eq!(active_marks[0].id, mark.id);

    // Archiving changes management state, not historical data or associations.
    let archived = projects.set_archived(project.id, true).await.unwrap().unwrap();
    assert!(archived.archived_at.is_some());
    assert_eq!(archived.management_id, project.management_id);
    assert!(matches!(management.save(project.management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: Some(updated_daily_record.updated_at),
        note: "must not modify archived management page".into(),
        elements: vec![],
        summary: "".into(),
    }).await.unwrap(), crate::modules::management::repository::SaveManagementResult::ProjectUnavailable), "archived Projects must reject management writes");
    let historical_record = management.get(project.management_id, project.id, management_date).await.unwrap().unwrap();
    assert_eq!(historical_record.note, "updated management note");
    assert_eq!(historical_record.elements, vec!["first item".to_string(), "second item".to_string()]);
    let archived_management_days = management.list(project.management_id, project.id, 100, 0).await.unwrap();
    assert_eq!(archived_management_days.len(), 1, "archiving must preserve management history");
    assert!(management.list(wrong_management_id, project.id, 100, 0).await.unwrap().is_empty());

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
        note: None,
        start_at: None,
        end_at: None,
    }).await.unwrap().is_none());
    assert!(activities_repo.update(activity.id, UpdateActivity {
        title: "must not be editable while archived".into(),
        content: None,
        note: None,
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
    assert_eq!(restored.management_id, project.management_id);
    assert!(matches!(management.save(project.management_id, project.id, management_date, SaveManagementDailyRecord {
        expected_updated_at: Some(updated_daily_record.updated_at),
        note: "management page restored".into(),
        elements: vec!["first item".into(), "second item".into()],
        summary: "restored".into(),
    }).await.unwrap(), crate::modules::management::repository::SaveManagementResult::Saved(_)), "restored Projects should resume management writes");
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
async fn runtime_role_has_only_application_data_privileges() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping database privilege test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 2).await.unwrap();
    database.migrate().await.unwrap();

    // CI uses a disposable PostgreSQL service and runs this test serially.
    // Never run it against a shared or production database.
    sqlx::query("DROP ROLE IF EXISTS lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();
    sqlx::query(
        "CREATE ROLE lifeflow_app NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS",
    )
    .execute(database.pool())
    .await
    .unwrap();

    // Match the grants configured for the runtime role in DEPLOYMENT.md.
    sqlx::query(
        "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO lifeflow_app",
    )
    .execute(database.pool())
    .await
    .unwrap();
    sqlx::query(
        "GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO lifeflow_app",
    )
    .execute(database.pool())
    .await
    .unwrap();

    // Simulate an overly broad default grant, then exercise startup cleanup.
    sqlx::query("GRANT ALL PRIVILEGES ON TABLE public._sqlx_migrations TO lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();
    database.migrate().await.unwrap();

    let privileges: (bool, bool, bool, bool, bool, bool, bool, bool, bool) =
        sqlx::query_as(
            "SELECT
                has_table_privilege('lifeflow_app', 'public.projects', 'SELECT'),
                has_table_privilege('lifeflow_app', 'public.projects', 'INSERT'),
                has_table_privilege('lifeflow_app', 'public.projects', 'UPDATE'),
                has_table_privilege('lifeflow_app', 'public.projects', 'DELETE'),
                has_table_privilege('lifeflow_app', 'public.projects', 'TRUNCATE'),
                has_schema_privilege('lifeflow_app', 'public', 'USAGE'),
                has_schema_privilege('lifeflow_app', 'public', 'CREATE'),
                has_table_privilege('lifeflow_app', 'public._sqlx_migrations', 'SELECT'),
                has_table_privilege('lifeflow_app', 'public._sqlx_migrations', 'INSERT')",
        )
        .fetch_one(database.pool())
        .await
        .unwrap();

    let role_attributes: (bool, bool, bool, bool, bool) = sqlx::query_as(
        "SELECT rolsuper, rolcreatedb, rolcreaterole, rolreplication, rolbypassrls
         FROM pg_roles WHERE rolname = 'lifeflow_app'",
    )
    .fetch_one(database.pool())
    .await
    .unwrap();

    // Exercise actual application CRUD under SET ROLE, not only ACL metadata.
    let mut connection = database.pool().acquire().await.unwrap();
    sqlx::query("SET ROLE lifeflow_app")
        .execute(&mut *connection)
        .await
        .unwrap();

    let project_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO projects (name) VALUES ('runtime-role-privilege-test') RETURNING id",
    )
    .fetch_one(&mut *connection)
    .await
    .unwrap();
    let selected_name: String =
        sqlx::query_scalar("SELECT name FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_one(&mut *connection)
            .await
            .unwrap();
    assert_eq!(selected_name, "runtime-role-privilege-test");

    sqlx::query("UPDATE projects SET name = 'runtime-role-updated' WHERE id = $1")
        .bind(project_id)
        .execute(&mut *connection)
        .await
        .unwrap();
    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(project_id)
        .execute(&mut *connection)
        .await
        .unwrap();

    let create_table = sqlx::query(
        "CREATE TABLE public.runtime_role_must_not_create_objects (id INTEGER)",
    )
    .execute(&mut *connection)
    .await;
    assert!(create_table.is_err(), "runtime role must not create schema objects");

    let truncate = sqlx::query("TRUNCATE TABLE public.projects")
        .execute(&mut *connection)
        .await;
    assert!(truncate.is_err(), "runtime role must not truncate application tables");

    sqlx::query("RESET ROLE")
        .execute(&mut *connection)
        .await
        .unwrap();
    drop(connection);

    // Remove the grants created above before dropping the disposable test role.
    sqlx::query("DROP OWNED BY lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();
    sqlx::query("DROP ROLE lifeflow_app")
        .execute(database.pool())
        .await
        .unwrap();

    assert!(privileges.0, "runtime role must read application data");
    assert!(privileges.1, "runtime role must insert application data");
    assert!(privileges.2, "runtime role must update application data");
    assert!(privileges.3, "runtime role must delete application data");
    assert!(!privileges.4, "runtime role must not truncate application tables");
    assert!(privileges.5, "runtime role needs schema USAGE");
    assert!(!privileges.6, "runtime role must not create schema objects");
    assert!(!privileges.7, "runtime role must not read SQLx migration metadata");
    assert!(!privileges.8, "runtime role must not modify SQLx migration metadata");
    assert_eq!(
        role_attributes,
        (false, false, false, false, false),
        "runtime role must not have elevated PostgreSQL role attributes"
    );
}


#[tokio::test]
async fn tag_names_are_unique_case_insensitively() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL tag uniqueness test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 2).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let name = format!("tag-case-test-{}", Uuid::new_v4());
    let tag = repository
        .create_tag(CreateTag { name: name.clone() })
        .await
        .unwrap();

    let duplicate = repository
        .create_tag(CreateTag { name: name.to_uppercase() })
        .await;

    assert!(matches!(
        duplicate,
        Err(sqlx::Error::Database(ref error))
            if error.code().as_deref() == Some("23505")
    ));

    repository.delete_tag(tag.id).await.unwrap();
}


#[tokio::test]
async fn archival_serializes_concurrent_activity_and_mark_creation() {
    use std::time::{Duration, Instant};

    async fn wait_for_project_row_lock(database: &Database) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let waiting = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (
                    SELECT 1 FROM pg_stat_activity
                    WHERE state = 'active'
                      AND wait_event_type = 'Lock'
                      AND query LIKE '%archived_at IS NULL FOR UPDATE%'
                )",
            )
            .fetch_one(database.pool())
            .await
            .unwrap();

            if waiting {
                return;
            }

            assert!(
                Instant::now() < deadline,
                "repository operation did not enter a PostgreSQL row-lock wait"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL archival concurrency test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 4).await.unwrap();
    database.migrate().await.unwrap();

    let projects = ProjectRepository::new(database.clone());
    let project = projects
        .create(CreateProject {
            name: format!("archival-race-test-{}", Uuid::new_v4()),
            description: None,
            outline: None,
            tags: vec![],
        })
        .await
        .unwrap();

    // Hold the project row lock and archive it without committing. A concurrent
    // Activity creation must wait for that lock, then observe the committed archive.
    let mut archive_tx = database.pool().begin().await.unwrap();
    sqlx::query("SELECT id FROM projects WHERE id=$1 FOR UPDATE")
        .bind(project.id)
        .fetch_one(&mut *archive_tx)
        .await
        .unwrap();
    sqlx::query("UPDATE projects SET archived_at=NOW() WHERE id=$1")
        .bind(project.id)
        .execute(&mut *archive_tx)
        .await
        .unwrap();

    let activity_repository = ActivityRepository::new(database.clone());
    let activity_task = tokio::spawn(async move {
        activity_repository
            .create(CreateActivity {
                project_id: Some(project.id),
                title: "concurrent activity".into(),
                content: None,
                note: None,
                start_at: None,
                end_at: None,
            })
            .await
    });

    wait_for_project_row_lock(&database).await;
    archive_tx.commit().await.unwrap();
    assert!(
        activity_task.await.unwrap().unwrap().is_none(),
        "Activity creation must be rejected after the archive commits"
    );

    // Re-activate the project so this second scenario exercises the same
    // active-to-archived transition rather than an already-archived row.
    projects.set_archived(project.id, false).await.unwrap().unwrap();

    // Repeat the same lock-order assertion for Mark creation.
    let mut archive_tx = database.pool().begin().await.unwrap();
    sqlx::query("SELECT id FROM projects WHERE id=$1 FOR UPDATE")
        .bind(project.id)
        .fetch_one(&mut *archive_tx)
        .await
        .unwrap();
    sqlx::query("UPDATE projects SET archived_at=NOW() WHERE id=$1")
        .bind(project.id)
        .execute(&mut *archive_tx)
        .await
        .unwrap();

    let mark_repository = MarkRepository::new(database.clone());
    let mark_task = tokio::spawn(async move {
        mark_repository
            .create(CreateMark {
                project_id: project.id,
                activity_id: None,
                title: "concurrent mark".into(),
                content: None,
                marked_at: None,
            })
            .await
    });

    wait_for_project_row_lock(&database).await;
    archive_tx.commit().await.unwrap();
    assert!(
        mark_task.await.unwrap().unwrap().is_none(),
        "Mark creation must be rejected after the archive commits"
    );

    sqlx::query("DELETE FROM projects WHERE id=$1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn concurrent_project_creation_assigns_distinct_sort_orders() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL project ordering test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 8).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let mut tasks = Vec::new();

    for index in 0..6 {
        let repository = repository.clone();
        tasks.push(tokio::spawn(async move {
            repository
                .create(CreateProject {
                    name: format!("concurrent-project-order-{index}-{}", Uuid::new_v4()),
                    description: None,
                    outline: None,
                    tags: vec![],
                })
                .await
                .unwrap()
        }));
    }

    let mut created = Vec::new();
    for task in tasks {
        created.push(task.await.unwrap());
    }

    let mut sort_orders = created.iter().map(|project| project.sort_order).collect::<Vec<_>>();
    sort_orders.sort_unstable();
    sort_orders.dedup();
    assert_eq!(
        sort_orders.len(),
        created.len(),
        "concurrent project creation must not assign duplicate sort_order values"
    );

    for project in created {
        sqlx::query("DELETE FROM projects WHERE id=$1")
            .bind(project.id)
            .execute(database.pool())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn unknown_project_tag_ids_are_reported_as_bad_requests() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL invalid tag reference test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 4).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let missing_tag_id = Uuid::new_v4();

    let create_error = repository
        .create(CreateProject {
            name: format!("invalid-tag-create-{}", Uuid::new_v4()),
            description: None,
            outline: None,
            tags: vec![missing_tag_id],
        })
        .await
        .unwrap_err();

    assert!(matches!(
        super::project::handlers::map_tag_reference_error(create_error),
        crate::error::AppError::BadRequest {
            code: "invalid_tag_ids",
            ..
        }
    ));

    let project = repository
        .create(CreateProject {
            name: format!("invalid-tag-update-{}", Uuid::new_v4()),
            description: Some("original description".into()),
            outline: None,
            tags: vec![],
        })
        .await
        .unwrap();

    let update_error = repository
        .update(
            project.id,
            UpdateProject {
                name: project.name.clone(),
                description: Some("must not be committed".into()),
                outline: None,
                tags: vec![missing_tag_id],
            },
        )
        .await
        .unwrap_err();

    assert!(matches!(
        super::project::handlers::map_tag_reference_error(update_error),
        crate::error::AppError::BadRequest {
            code: "invalid_tag_ids",
            ..
        }
    ));

    let unchanged = repository.get(project.id).await.unwrap().unwrap();
    assert_eq!(unchanged.description.as_deref(), Some("original description"));
    assert!(unchanged.tags.is_empty());

    sqlx::query("DELETE FROM projects WHERE id=$1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn restoring_an_active_project_does_not_change_its_order() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL restore idempotence test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 4).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let first = repository
        .create(CreateProject {
            name: format!("restore-order-first-{}", Uuid::new_v4()),
            description: None,
            outline: None,
            tags: vec![],
        })
        .await
        .unwrap();
    let second = repository
        .create(CreateProject {
            name: format!("restore-order-second-{}", Uuid::new_v4()),
            description: None,
            outline: None,
            tags: vec![],
        })
        .await
        .unwrap();

    repository.set_archived(first.id, true).await.unwrap().unwrap();
    let restored = repository.set_archived(first.id, false).await.unwrap().unwrap();
    assert!(restored.sort_order > second.sort_order);

    let repeated_restore = repository.set_archived(first.id, false).await.unwrap().unwrap();
    assert_eq!(
        repeated_restore.sort_order,
        restored.sort_order,
        "restoring an already-active project must preserve its current order"
    );

    sqlx::query("DELETE FROM projects WHERE id IN ($1, $2)")
        .bind(first.id)
        .bind(second.id)
        .execute(database.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn deleting_tag_cascades_project_tag_associations_only() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL tag cascade test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 4).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let tag = repository
        .create_tag(CreateTag {
            name: format!("tag-cascade-{}", Uuid::new_v4()),
        })
        .await
        .unwrap();
    let project = repository
        .create(CreateProject {
            name: format!("tag-cascade-project-{}", Uuid::new_v4()),
            description: None,
            outline: None,
            tags: vec![tag.id],
        })
        .await
        .unwrap();

    assert_eq!(project.tags, vec![tag.id]);
    assert!(repository.delete_tag(tag.id).await.unwrap());

    let refreshed = repository.get(project.id).await.unwrap().unwrap();
    assert!(
        refreshed.tags.is_empty(),
        "deleting a tag must cascade only its project-tag association"
    );

    sqlx::query("DELETE FROM projects WHERE id=$1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn deleting_tag_serializes_with_project_tag_assignment() {
    use std::time::{Duration, Instant};

    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL tag deletion concurrency test: TEST_DATABASE_URL is not set");
        return;
    };

    let database = Database::connect(&database_url, 4).await.unwrap();
    database.migrate().await.unwrap();

    let repository = ProjectRepository::new(database.clone());
    let tag = repository
        .create_tag(CreateTag {
            name: format!("tag-delete-race-{}", Uuid::new_v4()),
        })
        .await
        .unwrap();
    let project = repository
        .create(CreateProject {
            name: format!("tag-delete-race-project-{}", Uuid::new_v4()),
            description: Some("original description".into()),
            outline: None,
            tags: vec![tag.id],
        })
        .await
        .unwrap();

    // Hold the tag row lock so the project's FK check must wait before
    // deciding whether the requested tag still exists.
    let mut delete_tx = database.pool().begin().await.unwrap();
    sqlx::query("SELECT id FROM tags WHERE id=$1 FOR UPDATE")
        .bind(tag.id)
        .fetch_one(&mut *delete_tx)
        .await
        .unwrap();

    let update_repository = repository.clone();
    let project_id = project.id;
    let tag_id = tag.id;
    let update_task = tokio::spawn(async move {
        update_repository
            .update(
                project_id,
                UpdateProject {
                    name: "must roll back".into(),
                    description: Some("must not be committed".into()),
                    outline: None,
                    // Keep the same tag in the requested set. The repository
                    // must lock the current association's tag before replacing rows.
                    tags: vec![tag_id],
                },
            )
            .await
    });

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let waiting = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                SELECT 1 FROM pg_stat_activity
                WHERE state = 'active'
                  AND wait_event_type = 'Lock'
                  AND query LIKE '%SELECT id FROM tags WHERE id = ANY%'
            )",
        )
        .fetch_one(database.pool())
        .await
        .unwrap();

        if waiting {
            break;
        }

        assert!(
            Instant::now() < deadline,
            "project tag assignment did not wait for the locked tag row"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    sqlx::query("DELETE FROM tags WHERE id=$1")
        .bind(tag.id)
        .execute(&mut *delete_tx)
        .await
        .unwrap();
    delete_tx.commit().await.unwrap();

    let update_error = update_task.await.unwrap().unwrap_err();
    assert!(matches!(
        super::project::handlers::map_tag_reference_error(update_error),
        crate::error::AppError::BadRequest {
            code: "invalid_tag_ids",
            ..
        }
    ));

    let unchanged = repository.get(project.id).await.unwrap().unwrap();
    assert_eq!(unchanged.name, project.name);
    assert_eq!(unchanged.description.as_deref(), Some("original description"));
    assert!(unchanged.tags.is_empty());

    sqlx::query("DELETE FROM projects WHERE id=$1")
        .bind(project.id)
        .execute(database.pool())
        .await
        .unwrap();
}
