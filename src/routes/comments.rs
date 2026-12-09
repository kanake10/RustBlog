use axum::{
    Json,
    extract::{Extension, Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    models::{
        comment::{Comment, CreateComment, UpdateComment},
        user::CurrentUser,
    },
    state::AppState,
};

// CREATE COMMENT — AUTHENTICATED
pub async fn create_comment(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(post_id): Path<Uuid>,
    Json(payload): Json<CreateComment>,
) -> Result<(StatusCode, Json<Comment>), StatusCode> {
    let comment = state
        .comment_service
        .create_comment(post_id, user.id, payload.content)
        .await
        .map_err(|error| {
            tracing::error!("Create comment error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok((StatusCode::CREATED, Json(comment)))
}

// GET COMMENTS — PUBLIC
pub async fn get_comments_by_post(
    State(state): State<AppState>,
    Path(post_id): Path<Uuid>,
) -> Result<Json<Vec<Comment>>, StatusCode> {
    let comments = state
        .comment_service
        .get_comments_by_post(post_id)
        .await
        .map_err(|error| {
            tracing::error!("Get comments error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(comments))
}

// GET COMMENT — PUBLIC
pub async fn get_comment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Comment>, StatusCode> {
    let comment = state
        .comment_service
        .get_comment(id)
        .await
        .map_err(|error| {
            tracing::error!("Get comment error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    comment.map(Json).ok_or(StatusCode::NOT_FOUND)
}

// UPDATE COMMENT — OWNER OR ADMIN
pub async fn update_comment(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateComment>,
) -> Result<Json<Comment>, StatusCode> {
    let comment = state
        .comment_service
        .update_comment(id, user.id, user.role == "admin", payload.content)
        .await
        .map_err(|error| {
            tracing::error!("Update comment error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    comment.map(Json).ok_or(StatusCode::NOT_FOUND)
}

// DELETE COMMENT — OWNER OR ADMIN
pub async fn delete_comment(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let deleted = state
        .comment_service
        .delete_comment(id, user.id, user.role == "admin")
        .await
        .map_err(|error| {
            tracing::error!("Delete comment error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if !deleted {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
