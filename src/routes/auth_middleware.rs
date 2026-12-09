use crate::models::user::CurrentUser;
use crate::state::AppState;
use axum::{
    extract::State,
    http::{StatusCode, header},
    middleware::Next,
    response::Response,
};

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = request
        .headers()
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|cookies| {
            cookies.split(';').find_map(|cookie| {
                let cookie = cookie.trim();
                cookie.strip_prefix("session=")
            })
        });

    let Some(token) = token else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let user = state
        .auth_service
        .validate_session(token)
        .await
        .map_err(|error| {
            tracing::error!("Session validation failed: {}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let Some(user) = user else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    // Store authenticated user in request extensions.
    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
}
