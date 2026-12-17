pub mod handlers;
pub mod middleware;
pub mod error;

use axum::{Router, routing::post, middleware::from_fn};
use tower_http::services::ServeDir;
use config::Settings;
use std::sync::Arc;
use handlers::auth;
use sqlx::{Pool, Postgres};

pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: Pool<Postgres>,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/login", post(auth::login))
        .route("/register", post(auth::register))
        .with_state(state)
        .fallback_service(ServeDir::new("static"))
        .route_layer(from_fn(middleware::logging::log_handler))
}

