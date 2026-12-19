use crate::models::Customer;
use anyhow::Context;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

pub mod models;

const DATABASE_URL: &str = "DATABASE_URL";

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

impl AppState {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

pub async fn connect() -> anyhow::Result<PgPool> {
    let db_url =
        std::env::var(DATABASE_URL).with_context(|| format!("{DATABASE_URL} not found"))?;

    let pool = PgPoolOptions::new()
        .connect(&db_url)
        .await
        .context("Unable to connect to postgres")?;
    Ok(pool)
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/customers", get(customers))
        .with_state(state)
}

pub async fn run(listener: TcpListener, pool: PgPool) -> anyhow::Result<()> {
    let state = AppState::new(pool);
    let app = app(state);

    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn customers(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<Vec<Customer>>), StatusCode> {
    let customers = sqlx::query_as!(
        Customer,
        r#"SELECT id, email, name, plan AS "plan: _" , created_at FROM customers ORDER BY id"#
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::OK, Json(customers)))
}
