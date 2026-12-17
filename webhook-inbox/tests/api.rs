use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::PgPool;
use sqlx::types::Json;
use tower::ServiceExt;
use uuid::Uuid;
use webhook_inbox::{app, models::AppState};

// `#[sqlx::test]` gives every test its own empty database with the migrations
// applied, and passes in a pool connected to it.

/// Inserts a bin straight into the database and returns its ID.
async fn insert_bin(pool: &PgPool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query!("INSERT INTO bins (id) VALUES ($1)", id)
        .execute(pool)
        .await
        .unwrap();
    id
}

#[sqlx::test]
async fn health_return_200(pool: PgPool) {
    let app = app(AppState::new(pool));

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test]
async fn create_bin_return_id_and_store_it(pool: PgPool) {
    let app = app(AppState::new(pool.clone()));

    let response = app
        .oneshot(Request::post("/bins").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let id: Uuid = json["id"].as_str().unwrap().parse().unwrap();

    let stored = sqlx::query!("SELECT id FROM bins WHERE id = $1", id)
        .fetch_optional(&pool)
        .await
        .unwrap();
    assert!(stored.is_some());
}

#[sqlx::test]
async fn get_bin_return_bin_if_found(pool: PgPool) {
    let bin_id = insert_bin(&pool).await;
    let app = app(AppState::new(pool));

    let response = app
        .oneshot(
            Request::get(format!("/bins/{bin_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["id"], bin_id.to_string());
}

#[sqlx::test]
async fn get_bin_return_404_if_unknown(pool: PgPool) {
    let app = app(AppState::new(pool));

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

#[sqlx::test]
async fn capture_stores_request(pool: PgPool) {
    let bin_id = insert_bin(&pool).await;
    let app = app(AppState::new(pool.clone()));
    let query = "foo=bar";

    let response = app
        .oneshot(
            Request::post(format!("/in/{bin_id}?{query}"))
                .header("foo", "bar")
                .body(Body::from(serde_json::json!({"event": "push"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let captured = sqlx::query!(
        r#"SELECT method, query, body,
                  headers AS "headers: Json<Vec<(String, String)>>"
           FROM requests
           WHERE bin_id = $1"#,
        bin_id
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(captured.len(), 1);

    let request = &captured[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.query.as_deref(), Some(query));
    assert!(request.headers.contains(&("foo".into(), "bar".into())));
    assert_eq!(request.body, br#"{"event":"push"}"#);
}

#[sqlx::test]
async fn capture_return_404_if_unknown_bin(pool: PgPool) {
    let app = app(AppState::new(pool));

    let response = app
        .oneshot(
            Request::post(format!("/in/{}", Uuid::new_v4()))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn get_bin_returns_newest_requests_first(pool: PgPool) {
    let bin_id = insert_bin(&pool).await;
    let app = app(AppState::new(pool));

    for n in 1..=2 {
        app.clone()
            .oneshot(
                Request::post(format!("/in/{bin_id}?n={n}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
    }

    let response = app
        .oneshot(
            Request::get(format!("/bins/{bin_id}"))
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

async fn captured_body_json(pool: PgPool, body: Body) -> serde_json::Value {
    let bin_id = insert_bin(&pool).await;
    let app = app(AppState::new(pool));

    app.clone()
        .oneshot(Request::post(format!("/in/{bin_id}")).body(body).unwrap())
        .await
        .unwrap();

    let response = app
        .oneshot(
            Request::get(format!("/bins/{bin_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    json["requests"][0]["body"].clone()
}

#[sqlx::test]
async fn utf8_body_is_returned_as_text(pool: PgPool) {
    let body = captured_body_json(pool, Body::from("héllo")).await;
    assert_eq!(
        body,
        serde_json::json!({"encoding": "utf8", "data": "héllo"})
    );
}

#[sqlx::test]
async fn non_utf8_body_is_returned_as_base64(pool: PgPool) {
    let body = captured_body_json(pool, Body::from(vec![0xff, 0xfe, 0x00])).await;
    assert_eq!(
        body,
        serde_json::json!({"encoding": "base64", "data": "//4A"})
    );
}
