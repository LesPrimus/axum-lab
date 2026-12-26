use crate::api_response::ApiResponse;
use crate::models::{User, UserManager};
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;

pub async fn get_users(State(app_state): State<AppState>) -> Result<ApiResponse<User>, StatusCode> {
    let user_manager = UserManager::new(app_state.pool.clone());
    match user_manager.get_users().await {
        Ok(users) => Ok(ApiResponse::List(users)),
        Err(e) => {
            eprintln!("get_users: {e}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::models::UserManager;
    use crate::run::app;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use serde_json::Value;
    use sqlx::PgPool;
    use tower::ServiceExt;

    #[sqlx::test]
    async fn test_get_users(pool: PgPool) {
        UserManager::new(pool.clone())
            .insert_users([("user1", "user1@email.com"), ("user2", "user2@email.com")])
            .await
            .unwrap();
        let app = app(pool);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let users: Vec<Value> = serde_json::from_slice(&body).unwrap();
        let got: Vec<(&str, &str)> = users
            .iter()
            .map(|user| {
                (
                    user["name"].as_str().unwrap(),
                    user["email"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            got,
            [("user1", "user1@email.com"), ("user2", "user2@email.com")]
        );
    }

    #[sqlx::test]
    async fn test_get_users_empty(pool: PgPool) {
        let response = app(pool)
            .oneshot(
                Request::builder()
                    .uri("/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body[..], b"[]");
    }
}
