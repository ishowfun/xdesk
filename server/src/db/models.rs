use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub device_id: String,
    pub user_id: i64,
    pub device_name: String,
    pub platform: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub last_online: Option<DateTime<Utc>>,
    pub public_key: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct DeviceOnlineStatus {
    pub device_id: String,
    pub socket_id: String,
    pub public_ip: Option<String>,
    pub local_ip: Option<String>,
    pub nat_type: Option<String>,
    pub last_heartbeat: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ConnectionLog {
    pub id: i64,
    pub controller_device_id: String,
    pub agent_device_id: String,
    pub connection_type: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<i64>,
}
