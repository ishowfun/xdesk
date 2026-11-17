use axum::{
    body::Body,
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use crate::utils::jwt;
use super::{auth::AppState, error::ApiError};

pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, ApiError> {
    // 从 Authorization header 提取 token
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::Unauthorized("Missing or invalid authorization header".to_string()))?;

    // 验证 JWT
    let claims = jwt::verify_jwt(token, &state.config.auth.jwt_secret)
        .map_err(|_| ApiError::Unauthorized("Invalid token".to_string()))?;

    // 将 user_id 存入 request extensions
    req.extensions_mut().insert(claims.sub);

    Ok(next.run(req).await)
}
