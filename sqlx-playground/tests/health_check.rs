mod common;

use common::spawn_app;
use sqlx::PgPool;

#[sqlx::test]
async fn health_returns_200(pool: PgPool) {
    let app = spawn_app(pool).await;

    let response = reqwest::get(format!("{}/health", app.address))
        .await
        .expect("Failed to execute request");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
}
