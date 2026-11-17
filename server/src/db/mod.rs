pub mod models;

use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use crate::config::DatabaseConfig;

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        // 创建连接池 (mode=rwc 自动创建数据库文件)
        let pool = SqlitePoolOptions::new()
            .max_connections(10)
            .connect(&format!("sqlite:{}?mode=rwc", config.path))
            .await?;

        // 运行迁移
        sqlx::query(include_str!("../migrations/001_init.sql"))
            .execute(&pool)
            .await?;

        tracing::info!("Database initialized at {}", config.path);

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
