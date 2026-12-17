use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use uuid::Uuid;

pub mod models;

use crate::models::{AppState, Bin, CapturedRequest};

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

async fn create_bin(State(state): State<AppState>) -> Result<(StatusCode, Json<Bin>), StatusCode> {
    let bin = Bin::new();
    sqlx::query!("INSERT INTO bins (id) VALUES ($1)", bin.id)
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((StatusCode::CREATED, Json(bin)))
}

async fn get_bin(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Bin>, StatusCode> {
    // 404 unless the bin exists; a bin with no requests is still a valid bin.
    sqlx::query!("SELECT id FROM bins WHERE id = $1", id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let rows = sqlx::query!(
        r#"SELECT method, query, body, received_at,
                  headers AS "headers: sqlx::types::Json<Vec<(String, String)>>"
           FROM requests
           WHERE bin_id = $1
           ORDER BY id DESC"#,
        id
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let requests = rows
        .into_iter()
        .map(|row| CapturedRequest {
            method: row.method,
            query: row.query,
            headers: row.headers.0,
            body: row.body,
            timestamp: row.received_at,
        })
        .collect();

    Ok(Json(Bin { id, requests }))
}

async fn capture(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    method: Method,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, StatusCode> {
    let cr = CapturedRequest::new(&method, query, &headers, &body);

    sqlx::query!(
        "INSERT INTO requests (bin_id, method, query, headers, body, received_at)
                  VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        cr.method,
        cr.query,
        sqlx::types::Json(&cr.headers) as _,
        cr.body,
        cr.timestamp,
    )
    .execute(&state.pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(db) if db.is_foreign_key_violation() => StatusCode::NOT_FOUND,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    Ok(StatusCode::OK)
}
