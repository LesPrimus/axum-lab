use anyhow::Context;

use std::sync::Arc;
use webhook_inbox::{app, models::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app_state = Arc::new(AppState::default());

    let app = app(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8989")
        .await
        .context("failed to bind 127.0.0.1:8989")?;

    axum::serve(listener, app).await.context("Server error")?;
    Ok(())
}
