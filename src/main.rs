use axum::{Router, routing::get};
use backend::*;
use tokio::net::TcpListener;

use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let config: Arc<config::Settings> = Arc::new(
        config::load_configuration()?
    );

    let app = Router::new()
        .route("/", get(|| async { "hello" }));

    let listener = TcpListener::bind("127.0.0.1:8080").await?;

    println!("Сервер запущен: http://127.0.0.1:8080");

    axum::serve(listener, app).await?;

    Ok(())
}
