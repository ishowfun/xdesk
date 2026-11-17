use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::query_as;
use std::sync::Arc;

use super::error::{ApiError, ApiResult};
use crate::{
    config::Config,
    db::{models::User, Database},
    signaling::SessionManager,
    utils::{crypto, jwt},
};

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Config,
    pub session_manager: Arc<SessionManager>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> ApiResult<Json<AuthResponse>> {
    // 验证输入
    if req.username.is_empty() || req.password.len() < 6 {
        return Err(ApiError::BadRequest(
            "Username cannot be empty and password must be at least 6 characters".to_string(),
        ));
    }

    // 哈希密码
    let password_hash = crypto::hash_password(&req.password)?;

    // 插入用户
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, email) VALUES (?, ?, ?)"
    )
    .bind(&req.username)
    .bind(&password_hash)
    .bind(&req.email)
    .execute(state.db.pool())
    .await?;

    let user_id = result.last_insert_rowid();

    // 生成 JWT
    let token = jwt::generate_jwt(user_id, &state.config.auth)?;

    tracing::info!("User registered: {} (id: {})", req.username, user_id);

    Ok(Json(AuthResponse { token, user_id }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<AuthResponse>> {
    // 查询用户
    let user: User = query_as("SELECT * FROM users WHERE username = ?")
        .bind(&req.username)
        .fetch_optional(state.db.pool())
        .await?
        .ok_or_else(|| ApiError::Unauthorized("Invalid username or password".to_string()))?;

    // 验证密码
    let valid = crypto::verify_password(&req.password, &user.password_hash)?;
    if !valid {
        return Err(ApiError::Unauthorized("Invalid username or password".to_string()));
    }

    // 生成 JWT
    let token = jwt::generate_jwt(user.id, &state.config.auth)?;

    tracing::info!("User logged in: {} (id: {})", user.username, user.id);

    Ok(Json(AuthResponse { token, user_id: user.id }))
}
