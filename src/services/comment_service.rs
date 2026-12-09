use sqlx::PgPool;
use uuid::Uuid;

use crate::models::comment::Comment;

#[derive(Clone)]
pub struct CommentService {
    db: PgPool,
}

impl CommentService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // CREATE COMMENT
    pub async fn create_comment(
        &self,
        post_id: Uuid,
        user_id: Uuid,
        content: String,
    ) -> Result<Comment, sqlx::Error> {
        sqlx::query_as::<_, Comment>(
            r#"
            INSERT INTO comments (post_id, user_id, content)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
        )
        .bind(post_id)
        .bind(user_id)
        .bind(content)
        .fetch_one(&self.db)
        .await
    }

    // GET COMMENTS FOR POST
    pub async fn get_comments_by_post(&self, post_id: Uuid) -> Result<Vec<Comment>, sqlx::Error> {
        sqlx::query_as::<_, Comment>(
            r#"
            SELECT *
            FROM comments
            WHERE post_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(post_id)
        .fetch_all(&self.db)
        .await
    }

    // GET COMMENT
    pub async fn get_comment(&self, id: Uuid) -> Result<Option<Comment>, sqlx::Error> {
        sqlx::query_as::<_, Comment>("SELECT * FROM comments WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
    }

    // UPDATE COMMENT — OWNER OR ADMIN
    pub async fn update_comment(
        &self,
        id: Uuid,
        user_id: Uuid,
        is_admin: bool,
        content: Option<String>,
    ) -> Result<Option<Comment>, sqlx::Error> {
        sqlx::query_as::<_, Comment>(
            r#"
            UPDATE comments
            SET
                content = COALESCE($1, content),
                updated_at = NOW()
            WHERE id = $2
              AND (user_id = $3 OR $4 = TRUE)
            RETURNING *
            "#,
        )
        .bind(content)
        .bind(id)
        .bind(user_id)
        .bind(is_admin)
        .fetch_optional(&self.db)
        .await
    }

    // DELETE COMMENT — OWNER OR ADMIN
    pub async fn delete_comment(
        &self,
        id: Uuid,
        user_id: Uuid,
        is_admin: bool,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM comments
            WHERE id = $1
              AND (user_id = $2 OR $3 = TRUE)
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(is_admin)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
