use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;
use webhook_inbox::{app, models::AppState};

#[tokio::test]
async fn health_return_200() {
    let app = app(Arc::new(AppState::default()));

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn create_bin_return_id_and_store_it() {
    let state = Arc::new(AppState::default());
    let app = app(state.clone());

    let response = app
        .oneshot(Request::post("/bins").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let id: Uuid = json["id"].as_str().unwrap().parse().unwrap();

    assert!(state.bins.read().unwrap().contains_key(&id));
}
