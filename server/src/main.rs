use anyhow::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use tower_http::trace::TraceLayer;

mod config;
mod db;
mod utils;
mod api;
mod signaling;
mod stun;
mod turn;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "xdesk_server=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 加载配置
    let config = config::Config::load("config.toml")?;
    tracing::info!("Configuration loaded successfully");

    // 创建数据目录
    if let Some(parent) = std::path::Path::new(&config.database.path).parent() {
        std::fs::create_dir_all(parent)?;
    }

    // 初始化数据库
    let db = db::Database::new(&config.database).await?;
    tracing::info!("Database ready");

    // 创建应用状态
    let state = api::auth::AppState {
        db,
        config: config.clone(),
        session_manager: Arc::new(signaling::SessionManager::new()),
    };

    // 创建路由
    let app = api::create_router(state)
        .layer(TraceLayer::new_for_http());

    // 启动 STUN/TURN 统一服务器（共享 UDP 3478 端口）
    // TURN 服务器内部调度 STUN Binding Request
    let stun_turn_addr: SocketAddr = format!("{}:{}", config.server.host, config.server.stun_port).parse()?;
    let turn_server = turn::TurnServer::new(stun_turn_addr, config.turn.clone());
    tokio::spawn(async move {
        if let Err(e) = turn_server.start().await {
            tracing::error!("STUN/TURN server error: {}", e);
        }
    });

    // 启动 HTTP 服务器
    let addr = format!("{}:{}", config.server.host, config.server.http_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("HTTP server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
