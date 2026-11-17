pub mod auth;
pub mod device;
pub mod error;
pub mod middleware;

use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use crate::signaling;

pub fn create_router(state: auth::AppState) -> Router {
    // 公开路由
    let public_routes = Router::new()
        .route("/api/register", post(auth::register))
        .route("/api/login", post(auth::login))
        .route("/api/device/verify", post(device::verify_device))
        .route("/ws/signaling", get(signaling::websocket_handler));

    // 需要认证的路由
    let protected_routes = Router::new()
        .route("/api/device/register", post(device::register_device))
        .route("/api/devices", get(device::list_devices))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth_middleware,
        ));

    public_routes
        .merge(protected_routes)
        .with_state(state)
}
