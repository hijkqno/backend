use std::sync::Arc;

mod config;

use config::{Settings, load_configuration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config: Arc<Settings> = Arc::new(load_configuration()?);

    println!("Hello, world!");
    Ok(())
}
