use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use std::sync::Arc;
use app::{
    routes::{
        AppState, create_router,
    }
};
use config::{
    Settings, load_configuration,
    Profile, load_profile};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .init();

    let config: Arc<Settings> = Arc::new(
        load_configuration()?
    );

    let profile: Profile = load_profile()
        .expect("invalid PROFILE in env");

    let database_url: String = std::env::var("DATABASE_URL")
        .expect("invalid DATABASE_URL");
    
    let pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections.into())
        .connect(database_url.as_str())
        .await?;
    tracing::info!("База данных подключена");

    sqlx::migrate!("../../migrations").run(&pool).await?;
    tracing::info!("Миграции обновлены");

    let app_state = Arc::new(AppState {
        settings: config.clone(),
        pool: pool,
    });

    let app = create_router(app_state);

    let addr: String = format!("{addr}:{port}",
        addr = match profile {
            Profile::Development => "127.0.0.1",
            Profile::Production => "0.0.0.0",
        },
        port = config.server.port,
    );

    let listener = TcpListener::bind(&addr).await?;

    tracing::info!("Сервер запущен: http://{addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Сервер остановлен");
    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await.expect("He удалось установить обработчик Ctrl+C");
}