use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::state::AppState;

pub mod auth;
pub mod auth_middleware;
pub mod comments;
pub mod posts;

pub fn create_router(state: AppState) -> Router {
    let auth_layer =
        middleware::from_fn_with_state(state.clone(), auth_middleware::auth_middleware);

    // Public routes
    let public_routes = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/posts", get(posts::get_posts))
        .route("/api/posts/{id}", get(posts::get_post))
        .route(
            "/api/posts/{id}/comments",
            get(comments::get_comments_by_post),
        )
        .route("/api/comments/{id}", get(comments::get_comment));

    // Protected post routes
    let protected_post_routes = Router::new()
        .route("/api/posts", post(posts::create_post))
        .route(
            "/api/posts/{id}",
            axum::routing::patch(posts::update_post).delete(posts::delete_post),
        )
        .route_layer(auth_layer.clone());

    // Protected comment routes
    let protected_comment_routes = Router::new()
        .route("/api/posts/{id}/comments", post(comments::create_comment))
        .route(
            "/api/comments/{id}",
            axum::routing::patch(comments::update_comment).delete(comments::delete_comment),
        )
        .route_layer(auth_layer.clone());

    // Protected authentication routes
    let protected_auth_routes = Router::new()
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/logout-all", post(auth::logout_all))
        .route_layer(auth_layer);

    public_routes
        .merge(protected_post_routes)
        .merge(protected_comment_routes)
        .merge(protected_auth_routes)
        .with_state(state)
}
