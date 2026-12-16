use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use uuid::Uuid;

pub mod models;

use crate::models::{AppState, Bin};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/bins", post(create_bin))
        .route("/bins/{id}", get(get_bin))
        .route("/in/{id}", any(capture))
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

async fn capture(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    method: Method,
    RawQuery(q): RawQuery,
    headers: HeaderMap,
) -> StatusCode {
    let mut bins = state.bins.write().unwrap();
    let Some(bin) = bins.get_mut(&id) else {
        return StatusCode::NOT_FOUND;
    };

    dbg!(method.to_string());
    dbg!(q);
    StatusCode::OK
}
