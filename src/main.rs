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

    let profile: String = std::env::var("PROFILE")
        .unwrap_or(String::from("PROD"));

    let app = Router::new()
        .route("/", get(|| async { "hello" }));

    let addr: String = format!("{addr}:{port}",
        addr = match profile.as_str() {
            "DEV" => "127.0.0.1",
            "PROD" => "0.0.0.0",
            _ => panic!("invalid profile")
        },
        port = config.port
    );

    let listener = TcpListener::bind(&addr).await?;

    println!("Сервер запущен: http://{addr}");

    axum::serve(listener, app).await?;

    Ok(())
}
