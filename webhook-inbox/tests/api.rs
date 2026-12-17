use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use uuid::Uuid;
use webhook_inbox::models::Bin;
use webhook_inbox::{app, models::AppState};

#[tokio::test]
async fn health_return_200() {
    let app = app(AppState::default());

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn create_bin_return_id_and_store_it() {
    let state = AppState::default();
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

#[tokio::test]
async fn get_bin_return_bin_if_found() {
    let state = AppState::default();
    let bin = Bin::default();
    state.bins.write().unwrap().insert(bin.id, bin.clone());

    let app = app(state);

    let response = app
        .oneshot(
            Request::get(format!("/bins/{}", bin.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["id"], bin.id.to_string());
}

#[tokio::test]
async fn get_bin_return_404_if_unknown() {
    let app = app(AppState::default());

    let response = app
        .oneshot(
            Request::get(format!("/bins/{}", Uuid::new_v4()))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn capture_stores_request() {
    let bin = Bin::new();
    let state = AppState::default();
    state.bins.write().unwrap().insert(bin.id, bin.clone());

    let app = app(state.clone());
    let query = "foo=bar";

    let response = app
        .oneshot(
            Request::post(format!("/in/{}?{query}", bin.id))
                .header("foo", "bar")
                .body(Body::from(serde_json::json!({"event": "push"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let bins = state.bins.read().unwrap();
    let captured = &bins[&bin.id].requests;
    assert_eq!(captured.len(), 1);

    let request = &captured[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.query.as_deref(), Some(query));
    assert!(request.headers.contains(&("foo".into(), "bar".into())));
    assert_eq!(request.body, br#"{"event":"push"}"#);
}

#[tokio::test]
async fn get_bin_returns_newest_requests_first() {
    let bin = Bin::new();
    let state = AppState::default();
    state.bins.write().unwrap().insert(bin.id, bin.clone());
    let app = app(state);

    for n in 1..=2 {
        app.clone()
            .oneshot(
                Request::post(format!("/in/{}?n={n}", bin.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
    }

    let response = app
        .oneshot(
            Request::get(format!("/bins/{}", bin.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["requests"][0]["query"], "n=2");
    assert_eq!(json["requests"][1]["query"], "n=1");
}

async fn captured_body_json(body: Body) -> serde_json::Value {
    let bin = Bin::new();
    let state = AppState::default();
    state.bins.write().unwrap().insert(bin.id, bin.clone());
    let app = app(state);

    app.clone()
        .oneshot(Request::post(format!("/in/{}", bin.id)).body(body).unwrap())
        .await
        .unwrap();

    let response = app
        .oneshot(
            Request::get(format!("/bins/{}", bin.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    json["requests"][0]["body"].clone()
}

#[tokio::test]
async fn utf8_body_is_returned_as_text() {
    let body = captured_body_json(Body::from("héllo")).await;
    assert_eq!(
        body,
        serde_json::json!({"encoding": "utf8", "data": "héllo"})
    );
}

#[tokio::test]
async fn non_utf8_body_is_returned_as_base64() {
    let body = captured_body_json(Body::from(vec![0xff, 0xfe, 0x00])).await;
    assert_eq!(
        body,
        serde_json::json!({"encoding": "base64", "data": "//4A"})
    );
}
