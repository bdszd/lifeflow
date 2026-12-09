use sqlx::PgPool;
use crate::modules::mark::model::{CreateMark,Mark};
#[derive(Clone)]
pub struct MarkRepository { pool:PgPool }
impl MarkRepository {
 pub fn new(pool:PgPool)->Self { Self{pool} }
 pub async fn list(&self)->Result<Vec<Mark>,sqlx::Error> {
  sqlx::query_as::<_,Mark>("SELECT id,project_id,activity_id,title,content,marked_at,created_at,updated_at FROM marks ORDER BY COALESCE(marked_at,created_at) DESC LIMIT 500").fetch_all(&self.pool).await
 }
 pub async fn create(&self,input:CreateMark)->Result<Mark,sqlx::Error> {
  sqlx::query_as::<_,Mark>("INSERT INTO marks(project_id,activity_id,title,content,marked_at) VALUES($1,$2,$3,$4,$5) RETURNING id,project_id,activity_id,title,content,marked_at,created_at,updated_at")
   .bind(input.project_id).bind(input.activity_id).bind(input.title).bind(input.content).bind(input.marked_at).fetch_one(&self.pool).await
 }
}
