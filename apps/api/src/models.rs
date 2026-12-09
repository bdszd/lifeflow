use axum::{extract::State, http::StatusCode, Json};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use crate::AppState;

#[derive(Debug, Serialize, FromRow)]
pub struct Project { pub id: Uuid, pub name: String, pub description: Option<String>, pub outline: Option<String>, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>, pub archived_at: Option<DateTime<Utc>> }
#[derive(Debug, Deserialize)]
pub struct CreateProject { pub name: String, pub description: Option<String>, pub outline: Option<String> }

#[derive(Debug, Serialize, FromRow)]
pub struct Activity { pub id: Uuid, pub project_id: Option<Uuid>, pub title: String, pub content: Option<String>, pub start_at: Option<DateTime<Utc>>, pub end_at: Option<DateTime<Utc>>, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc> }
#[derive(Debug, Deserialize)]
pub struct CreateActivity { pub project_id: Option<Uuid>, pub title: String, pub content: Option<String>, pub start_at: Option<DateTime<Utc>>, pub end_at: Option<DateTime<Utc>> }

#[derive(Debug, Serialize, FromRow)]
pub struct Mark { pub id: Uuid, pub project_id: Uuid, pub activity_id: Option<Uuid>, pub title: String, pub content: Option<String>, pub marked_at: Option<DateTime<Utc>>, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc> }
#[derive(Debug, Deserialize)]
pub struct CreateMark { pub project_id: Uuid, pub activity_id: Option<Uuid>, pub title: String, pub content: Option<String>, pub marked_at: Option<DateTime<Utc>> }

#[derive(Debug, Serialize)]
pub struct ApiError { pub error: String }

pub async fn list_projects(State(s): State<AppState>) -> Result<Json<Vec<Project>>, (StatusCode, Json<ApiError>)> {
 let rows = sqlx::query_as::<_, Project>("SELECT id,name,description,outline,created_at,updated_at,archived_at FROM projects WHERE archived_at IS NULL ORDER BY updated_at DESC").fetch_all(&s.db).await.map_err(internal_error)?; Ok(Json(rows))
}
pub async fn create_project(State(s): State<AppState>, Json(i): Json<CreateProject>) -> Result<(StatusCode, Json<Project>), (StatusCode, Json<ApiError>)> {
 let row = sqlx::query_as::<_, Project>("INSERT INTO projects(name,description,outline) VALUES($1,$2,$3) RETURNING id,name,description,outline,created_at,updated_at,archived_at").bind(i.name).bind(i.description).bind(i.outline).fetch_one(&s.db).await.map_err(internal_error)?; Ok((StatusCode::CREATED, Json(row)))
}
pub async fn list_activities(State(s): State<AppState>) -> Result<Json<Vec<Activity>>, (StatusCode, Json<ApiError>)> {
 let rows = sqlx::query_as::<_, Activity>("SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at FROM activities ORDER BY COALESCE(start_at,created_at) DESC LIMIT 500").fetch_all(&s.db).await.map_err(internal_error)?; Ok(Json(rows))
}
pub async fn create_activity(State(s): State<AppState>, Json(i): Json<CreateActivity>) -> Result<(StatusCode, Json<Activity>), (StatusCode, Json<ApiError>)> {
 if let (Some(start),Some(end)) = (&i.start_at,&i.end_at) { if end < start { return Err((StatusCode::BAD_REQUEST,Json(ApiError{error:"end_at must not be earlier than start_at".into()}))); } }
 let row = sqlx::query_as::<_, Activity>("INSERT INTO activities(project_id,title,content,start_at,end_at) VALUES($1,$2,$3,$4,$5) RETURNING id,project_id,title,content,start_at,end_at,created_at,updated_at").bind(i.project_id).bind(i.title).bind(i.content).bind(i.start_at).bind(i.end_at).fetch_one(&s.db).await.map_err(internal_error)?; Ok((StatusCode::CREATED,Json(row)))
}
pub async fn list_marks(State(s): State<AppState>) -> Result<Json<Vec<Mark>>, (StatusCode, Json<ApiError>)> {
 let rows = sqlx::query_as::<_, Mark>("SELECT id,project_id,activity_id,title,content,marked_at,created_at,updated_at FROM marks ORDER BY COALESCE(marked_at,created_at) DESC LIMIT 500").fetch_all(&s.db).await.map_err(internal_error)?; Ok(Json(rows))
}
pub async fn create_mark(State(s): State<AppState>, Json(i): Json<CreateMark>) -> Result<(StatusCode, Json<Mark>), (StatusCode, Json<ApiError>)> {
 let row = sqlx::query_as::<_, Mark>("INSERT INTO marks(project_id,activity_id,title,content,marked_at) VALUES($1,$2,$3,$4,$5) RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at").bind(i.project_id).bind(i.activity_id).bind(i.title).bind(i.content).bind(i.marked_at).fetch_one(&s.db).await.map_err(internal_error)?; Ok((StatusCode::CREATED,Json(row)))
}
fn internal_error(e: sqlx::Error) -> (StatusCode, Json<ApiError>) { tracing::error!(?e,"database operation failed"); (StatusCode::INTERNAL_SERVER_ERROR,Json(ApiError{error:"internal server error".into()})) }
