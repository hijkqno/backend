use axum::{Router, routing::get};
use tokio::net::TcpListener;
use std::sync::Arc;
use backend::{
    config::{
        Settings, load_configuration,
        Profile, load_profile,
    }
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let config: Arc<Settings> = Arc::new(
        load_configuration()?
    );

    let profile: Profile = load_profile()
        .expect("invalid PROFILE");

    let app = Router::new()
        .route("/", get(|| async { "hello" }));

    let addr: String = format!("{addr}:{port}",
        addr = match profile {
            Profile::Development => "127.0.0.1",
            Profile::Production => "0.0.0.0",
        },
        port = config.server.port,
    );

    let listener = TcpListener::bind(&addr).await?;

    println!("Сервер запущен: http://{addr}");

    axum::serve(listener, app).await?;

    Ok(())
}
