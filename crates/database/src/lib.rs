use config::DatabaseSettings;
use sqlx::{PgPool, postgres::PgPoolOptions};


pub async fn pool(cfg: &DatabaseSettings, url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(cfg.max_connections.get())
        .min_connections(cfg.min_connections.get())
        .connect(url)
        .await
}


