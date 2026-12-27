use crate::api_error::ApiError;
use crate::models::{User, UserManager};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};

pub async fn get_users(State(app_state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    let user_manager = UserManager::new(app_state.pool.clone());
    let users = user_manager.get_users().await?;
    Ok(Json(users))
}

pub async fn get_user(
    State(app_state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    let user_manager = UserManager::new(app_state.pool.clone());
    let user = user_manager
        .get_user(user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(user))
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

    #[sqlx::test]
    async fn test_get_user(pool: PgPool) {
        let user = UserManager::new(pool.clone())
            .insert_user("foo", "foo@email.com")
            .await
            .unwrap();

        let app = app(pool);

        let response = app
            .oneshot(
                Request::builder()
                    .uri(format!("/users/{}", user.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["id"], user.id);
        assert_eq!(body["name"], user.name);
        assert_eq!(body["email"], user.email);
    }

    #[sqlx::test]
    async fn test_get_user_not_found(pool: PgPool) {
        let response = app(pool)
            .oneshot(
                Request::builder()
                    .uri("/users/9999999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
