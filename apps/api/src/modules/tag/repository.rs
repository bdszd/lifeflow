use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::database::Database,
    modules::tag::model::{CreateTimelineTag, TimelineTag, UpdateTimelineTag},
};

#[derive(Clone)]
pub struct TimelineTagRepository {
    database: Database,
}

impl TimelineTagRepository {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub async fn list(
        &self,
        from: Option<DateTime<Utc>>,
        to: Option<DateTime<Utc>>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<TimelineTag>, sqlx::Error> {
        sqlx::query_as::<_, TimelineTag>(
            "SELECT id,title,content,tagged_at,created_at,updated_at
             FROM timeline_tags
             WHERE ($1::timestamptz IS NULL OR tagged_at >= $1)
               AND ($2::timestamptz IS NULL OR tagged_at < $2)
             ORDER BY tagged_at ASC, id ASC
             LIMIT $3 OFFSET $4",
        )
        .bind(from)
        .bind(to)
        .bind(limit)
        .bind(offset)
        .fetch_all(self.database.pool())
        .await
    }

    pub async fn create(
        &self,
        input: CreateTimelineTag,
    ) -> Result<TimelineTag, sqlx::Error> {
        sqlx::query_as::<_, TimelineTag>(
            "INSERT INTO timeline_tags(title,content,tagged_at)
             VALUES($1,$2,$3)
             RETURNING id,title,content,tagged_at,created_at,updated_at",
        )
        .bind(input.title)
        .bind(input.content)
        .bind(input.tagged_at)
        .fetch_one(self.database.pool())
        .await
    }

    pub async fn update(
        &self,
        id: Uuid,
        input: UpdateTimelineTag,
    ) -> Result<Option<TimelineTag>, sqlx::Error> {
        sqlx::query_as::<_, TimelineTag>(
            "UPDATE timeline_tags
             SET title=$2,content=$3,tagged_at=$4,updated_at=NOW()
             WHERE id=$1
             RETURNING id,title,content,tagged_at,created_at,updated_at",
        )
        .bind(id)
        .bind(input.title)
        .bind(input.content)
        .bind(input.tagged_at)
        .fetch_optional(self.database.pool())
        .await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM timeline_tags WHERE id=$1")
            .bind(id)
            .execute(self.database.pool())
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
