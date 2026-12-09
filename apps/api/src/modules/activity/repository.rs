use sqlx::PgPool;
use crate::modules::activity::model::{Activity, CreateActivity};
#[derive(Clone)]
pub struct ActivityRepository { pool: PgPool }
impl ActivityRepository {
 pub fn new(pool: PgPool) -> Self { Self { pool } }
 pub async fn list(&self) -> Result<Vec<Activity>, sqlx::Error> {
  sqlx::query_as::<_, Activity>("SELECT id,project_id,title,content,start_at,end_at,created_at,updated_at FROM activities ORDER BY COALESCE(start_at,created_at) DESC LIMIT 500").fetch_all(&self.pool).await
 }
 pub async fn create(&self, input: CreateActivity) -> Result<Activity, sqlx::Error> {
  sqlx::query_as::<_, Activity>("INSERT INTO activities(project_id,title,content,start_at,end_at) VALUES($1,$2,$3,$4,$5) RETURNING id,project_id,title,content,start_at,end_at,created_at,updated_at")
   .bind(input.project_id).bind(input.title).bind(input.content).bind(input.start_at).bind(input.end_at).fetch_one(&self.pool).await
 }
}
