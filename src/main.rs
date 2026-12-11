use tower_http::services::ServeDir;
use axum::{Form, Router, routing::post};
use sqlx::postgres::PgPoolOptions;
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
        .expect("invalid PROFILE in env");

    let database_url: String = std::env::var("DATABASE_URL")
        .expect("invalid DATABASE_URL");
    
    let pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections.into())
        .connect(database_url.as_str())
        .await?;
    println!("База данных подключена");

    sqlx::migrate!().run(&pool).await?;
    println!("Миграции обновлены");

    let app = Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
        .fallback_service(ServeDir::new("static"));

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

#[derive(Debug, serde::Deserialize)]
struct UserLogin {
    username: String,
    password: String,
}

async fn login(Form(data): Form<UserLogin>) -> String {
    todo!()
}

#[derive(Debug, serde::Deserialize)]
struct UserRegister {
    username: String,
    email: String,
    password: String,
}

async fn register(Form(data): Form<UserRegister>) -> String {
    todo!()
}
