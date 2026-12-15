mod models;

use crate::models::{AppState, Bin};
use anyhow::Context;
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app_state = Arc::new(AppState::new());

    let app = Router::new()
        .route("/health", get(health))
        .route("/bins", post(create_bin))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8989")
        .await
        .context("failed to bind 127.0.0.1:8989")?;

    axum::serve(listener, app).await.context("Server error")?;
    Ok(())
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn create_bin(State(state): State<Arc<AppState>>) -> (StatusCode, Json<Bin>) {
    let new_bin = Bin::new();
    state
        .bins
        .write()
        .unwrap()
        .insert(new_bin.id, new_bin.clone());
    (StatusCode::CREATED, Json(new_bin))
}
