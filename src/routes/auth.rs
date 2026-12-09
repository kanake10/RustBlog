use axum::{
    Json,
    extract::{Extension, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::{
    models::user::{CurrentUser, LoginRequest, RegisterRequest},
    state::AppState,
};

// Register
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Response {
    let username = payload.username.trim().to_lowercase();

    let email = payload
        .email
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty());

    if username.len() < 3 || username.len() > 100 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Username must be 3-100 characters"})),
        )
            .into_response();
    }

    if payload.password.len() < 8 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Password must be at least 8 characters"})),
        )
            .into_response();
    }

    if let Some(ref email) = email {
        if !email.contains('@') || !email.contains('.') {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid email address"})),
            )
                .into_response();
        }
    }

    match state
        .auth_service
        .register(username, email, payload.password)
        .await
    {
        Ok(user) => (StatusCode::CREATED, Json(user)).into_response(),

        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => (
            StatusCode::CONFLICT,
            Json(json!({"error": "Username or email already exists"})),
        )
            .into_response(),

        Err(error) => {
            tracing::error!("Registration error: {error}");

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Registration failed"})),
            )
                .into_response()
        }
    }
}

// Login
pub async fn login(State(state): State<AppState>, Json(payload): Json<LoginRequest>) -> Response {
    let identifier = payload.identifier.trim();

    if identifier.is_empty() || payload.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Identifier and password are required"})),
        )
            .into_response();
    }

    match state
        .auth_service
        .login(identifier, &payload.password)
        .await
    {
        Ok(Some((user, token))) => {
            let secure =
                std::env::var("COOKIE_SECURE").unwrap_or_else(|_| "false".to_string()) == "true";

            let secure_flag = if secure { "; Secure" } else { "" };

            let cookie = format!(
                "session={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age=604800{secure_flag}"
            );

            let cookie = match HeaderValue::try_from(cookie) {
                Ok(cookie) => cookie,
                Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            };

            let mut response = (
                StatusCode::OK,
                Json(json!({
                    "message": "Login successful",
                    "user": user
                })),
            )
                .into_response();

            response.headers_mut().insert(header::SET_COOKIE, cookie);

            response
        }

        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Invalid username/email or password"})),
        )
            .into_response(),

        Err(error) => {
            tracing::error!("Login error: {error}");

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Login failed"})),
            )
                .into_response()
        }
    }
}

// Current user
pub async fn me(Extension(user): Extension<CurrentUser>) -> Json<CurrentUser> {
    Json(user)
}

// Logout current session
pub async fn logout(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let token = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|cookies| {
            cookies
                .split(';')
                .find_map(|cookie| cookie.trim().strip_prefix("session="))
        });

    if let Some(token) = token {
        if let Err(error) = state.auth_service.logout(token).await {
            tracing::error!("Logout error: {error}");

            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    }

    let secure = std::env::var("COOKIE_SECURE").unwrap_or_else(|_| "false".to_string()) == "true";

    let secure_flag = if secure { "; Secure" } else { "" };

    let clear_cookie =
        format!("session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{secure_flag}");

    let mut response = (StatusCode::OK, Json(json!({"message": "Logged out"}))).into_response();

    if let Ok(value) = HeaderValue::try_from(clear_cookie) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }

    response
}

// Logout all sessions
pub async fn logout_all(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
) -> Response {
    match state.auth_service.logout_all(user.id).await {
        Ok(()) => {
            let secure =
                std::env::var("COOKIE_SECURE").unwrap_or_else(|_| "false".to_string()) == "true";

            let secure_flag = if secure { "; Secure" } else { "" };

            let cookie =
                format!("session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{secure_flag}");

            let mut response = (
                StatusCode::OK,
                Json(json!({"message": "All sessions logged out"})),
            )
                .into_response();

            if let Ok(value) = HeaderValue::try_from(cookie) {
                response.headers_mut().insert(header::SET_COOKIE, value);
            }

            response
        }

        Err(error) => {
            tracing::error!("Logout-all error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
