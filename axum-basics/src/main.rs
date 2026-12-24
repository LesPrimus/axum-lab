use axum::{Json, Router};
use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::get;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000").await?;
    let app = app();

    axum::serve(listener, app).await?;
    Ok(())
}

fn app() -> Router {
    Router::new()
        .route("/plain", get(plain))
        .route("/files/{*path}", get(get_files))
        .route("/no-content", get(no_content))
        .route("/json", get(json))
}

async fn plain() -> &'static str {
    "Hello"
}

async fn get_files(Path(path): Path<String>) ->String {
    path
}

async fn no_content() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn json() -> Json<serde_json::Value> {
    Json(serde_json::json!({"Hello": "world"}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::Request;
    use axum::http::StatusCode;
    use axum::response::Response;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get_body(response: Response) -> axum::body::Bytes {
        response
            .into_body()
            .collect()
            .await
            .unwrap().to_bytes()
    }

    #[tokio::test]
    async fn plain_return_a_static_str() {
        let app = app();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/plain")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .expect("unable to get a response form plain");

        assert_eq!(response.status(), StatusCode::OK);

        let body = get_body(response).await;

        assert_eq!(body, "Hello")
    }

    #[tokio::test]
    async fn get_files_return_path() {
        let app = app();

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/files/foo/bar/jam")
                    .body(Body::empty())
                    .expect("unalbe tp body"),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = get_body(response).await;

        assert_eq!(body, "foo/bar/jam");
    }

    #[tokio::test]
    async fn test_no_content() {
        let app = app();
        let response = app
            .oneshot(
                Request::builder().uri("/no-content")
                    .body(Body::empty()).unwrap()
            ).await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn test_json() {
        let app = app();

        let response = app
            .oneshot(
                Request::builder().uri("/json")
                    .body(Body::empty())
                    .unwrap()
            ).await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = get_body(response).await;
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(body, serde_json::json!({"Hello": "world"}));

    }
}
