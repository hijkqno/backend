use backend::*;

use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config: Arc<config::Settings> = Arc::new(
        config::load_configuration()?
    );

    println!("Hello, world!");
    Ok(())
}
