pub mod auth;
pub mod error;

use axum::{
    routing::post,
    Router,
};

pub fn create_router(state: auth::AppState) -> Router {
    Router::new()
        .route("/api/register", post(auth::register))
        .route("/api/login", post(auth::login))
        .with_state(state)
}
