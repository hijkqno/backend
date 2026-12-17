pub mod handlers;



use axum::{Router, http::StatusCode, routing::post};
use tower_http::services::ServeDir;
use config::Settings;
use std::sync::Arc;
use handlers::auth;
use sqlx::{Pool, Postgres};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl axum::response::IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}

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
}

