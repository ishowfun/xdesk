use axum::{
    extract::{Extension, State},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::query_as;

use super::error::{ApiError, ApiResult};
use super::auth::AppState;
use crate::{
    db::models::Device,
    utils::{crypto, jwt},
};

#[derive(Debug, Deserialize)]
pub struct RegisterDeviceRequest {
    pub device_name: String,
    pub platform: String,
    pub public_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RegisterDeviceResponse {
    pub device_id: String,
    pub device_password: String,
}

#[derive(Debug, Deserialize)]
pub struct VerifyDeviceRequest {
    pub device_id: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct VerifyDeviceResponse {
    pub connection_token: String,
}

pub async fn register_device(
    State(state): State<AppState>,
    Extension(user_id): Extension<i64>,
    Json(req): Json<RegisterDeviceRequest>,
) -> ApiResult<Json<RegisterDeviceResponse>> {
    // 验证平台
    if !["windows", "macos", "android"].contains(&req.platform.as_str()) {
        return Err(ApiError::BadRequest("Invalid platform".to_string()));
    }

    // 生成设备 ID（确保唯一）
    let device_id = loop {
        let id = crypto::generate_device_id(state.config.auth.device_id_length);
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM devices WHERE device_id = ?")
            .bind(&id)
            .fetch_one(state.db.pool())
            .await?;

        if count == 0 {
            break id;
        }
    };

    // 生成设备密码
    let device_password = crypto::generate_random_password(12);
    let password_hash = crypto::hash_password(&device_password)?;

    // 插入设备
    sqlx::query(
        "INSERT INTO devices (device_id, user_id, device_name, platform, password_hash, public_key)
         VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(&device_id)
    .bind(user_id)
    .bind(&req.device_name)
    .bind(&req.platform)
    .bind(&password_hash)
    .bind(&req.public_key)
    .execute(state.db.pool())
    .await?;

    tracing::info!("Device registered: {} for user {}", device_id, user_id);

    Ok(Json(RegisterDeviceResponse {
        device_id,
        device_password,
    }))
}

pub async fn verify_device(
    State(state): State<AppState>,
    Json(req): Json<VerifyDeviceRequest>,
) -> ApiResult<Json<VerifyDeviceResponse>> {
    // 查询设备
    let device: Device = query_as("SELECT * FROM devices WHERE device_id = ?")
        .bind(&req.device_id)
        .fetch_optional(state.db.pool())
        .await?
        .ok_or_else(|| ApiError::Unauthorized("Invalid device credentials".to_string()))?;

    // 验证密码
    let valid = crypto::verify_password(&req.password, &device.password_hash)?;
    if !valid {
        return Err(ApiError::Unauthorized("Invalid device credentials".to_string()));
    }

    // 生成连接 token（使用 device 的 user_id）
    let connection_token = jwt::generate_jwt(device.user_id, &state.config.auth)?;

    tracing::info!("Device verified: {}", req.device_id);

    Ok(Json(VerifyDeviceResponse { connection_token }))
}

pub async fn list_devices(
    State(state): State<AppState>,
    Extension(user_id): Extension<i64>,
) -> ApiResult<Json<Vec<Device>>> {
    let devices: Vec<Device> = query_as("SELECT * FROM devices WHERE user_id = ? ORDER BY created_at DESC")
        .bind(user_id)
        .fetch_all(state.db.pool())
        .await?;

    Ok(Json(devices))
}
