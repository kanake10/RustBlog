use axum::{
    Json,
    extract::{Extension, Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    models::{
        post::{CreatePost, Post, UpdatePost},
        user::CurrentUser,
    },
    state::AppState,
};

// CREATE POST
pub async fn create_post(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<CreatePost>,
) -> Result<(StatusCode, Json<Post>), StatusCode> {
    let post = sqlx::query_as::<_, Post>(
        r#"
        INSERT INTO posts (author_id, title, content)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(user.id)
    .bind(payload.title)
    .bind(payload.content)
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Create post error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok((StatusCode::CREATED, Json(post)))
}

// GET POSTS — PUBLIC
pub async fn get_posts(State(state): State<AppState>) -> Result<Json<Vec<Post>>, StatusCode> {
    let posts = sqlx::query_as::<_, Post>("SELECT * FROM posts ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Get posts error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(posts))
}

// GET ONE POST — PUBLIC
pub async fn get_post(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Post>, StatusCode> {
    let post = sqlx::query_as::<_, Post>("SELECT * FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Get post error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    post.map(Json).ok_or(StatusCode::NOT_FOUND)
}

// UPDATE POST — OWNER OR ADMIN
pub async fn update_post(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePost>,
) -> Result<Json<Post>, StatusCode> {
    let post = sqlx::query_as::<_, Post>(
        r#"
        UPDATE posts
        SET
            title = COALESCE($1, title),
            content = COALESCE($2, content),
            published = COALESCE($3, published),
            updated_at = NOW()
        WHERE id = $4
          AND (author_id = $5 OR $6 = 'admin')
        RETURNING *
        "#,
    )
    .bind(payload.title)
    .bind(payload.content)
    .bind(payload.published)
    .bind(id)
    .bind(user.id)
    .bind(user.role)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Update post error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    post.map(Json).ok_or(StatusCode::NOT_FOUND)
}

// DELETE POST — OWNER OR ADMIN
pub async fn delete_post(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query(
        r#"
        DELETE FROM posts
        WHERE id = $1
          AND (author_id = $2 OR $3 = 'admin')
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.role)
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Delete post error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
