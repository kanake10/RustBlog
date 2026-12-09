use sqlx::PgPool;

use crate::services::{auth_service::AuthService, comment_service::CommentService};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub auth_service: AuthService,
    pub comment_service: CommentService,
}
