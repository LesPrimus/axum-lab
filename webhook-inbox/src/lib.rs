use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
pub mod models;

use crate::models::{AppState, Bin};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/bins", post(create_bin))
        .with_state(state)
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn create_bin(State(state): State<AppState>) -> (StatusCode, Json<Bin>) {
    let bin = Bin::default();
    state.bins.write().unwrap().insert(bin.id, bin.clone());
    (StatusCode::CREATED, Json(bin))
}
