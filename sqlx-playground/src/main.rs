use anyhow::Context;
use sqlx_playground::{connect, run};
use tokio::net::TcpListener;

const ADDR: &str = "127.0.0.1:9091";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let pool = connect().await?;
    let listener = TcpListener::bind(ADDR)
        .await
        .with_context(|| format!("Unable to bind {ADDR}"))?;

    run(listener, pool).await
}
