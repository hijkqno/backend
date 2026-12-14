pub mod auth;



use axum::{Router, routing::post};
use tower_http::services::ServeDir;
use super::config::Settings;
use std::sync::Arc;

pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: sqlx::Pool<sqlx::Postgres>,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/login", post(auth::login))
        .route("/register", post(auth::register))
        .with_state(state)
        .fallback_service(ServeDir::new("static"))
}
