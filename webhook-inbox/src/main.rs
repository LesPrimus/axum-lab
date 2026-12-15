use anyhow::Context;
use axum::{Router, http::StatusCode, routing::get};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new().route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8989")
        .await
        .context("failed to bind 127.0.0.1:8989")?;

    axum::serve(listener, app).await.context("Server error")?;
    Ok(())
}

async fn health() -> StatusCode {
    StatusCode::OK
}
