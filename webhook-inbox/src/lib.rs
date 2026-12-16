use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

pub mod models;

use crate::models::{AppState, Bin};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/bins", post(create_bin))
        .route("/bins/{id}", get(get_bin))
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

async fn get_bin(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Bin>, StatusCode> {
    let bins = state.bins.read().unwrap();
    bins.get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
