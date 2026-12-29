use crate::api_error::ApiError;
use crate::models::{User, UserManager};
use crate::requests::{CreateUser, UpdateUser};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

pub async fn get_users(State(app_state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let users = user_manager.get_users().await?;
    Ok(Json(users))
}

pub async fn get_user(
    State(app_state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let user = user_manager
        .get_user(user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(user))
}

pub async fn create_user(
    State(app_state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let user = user_manager.insert_user(input.name, input.email).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn create_users(
    State(app_state): State<AppState>,
    Json(input): Json<Vec<CreateUser>>,
) -> Result<(StatusCode, Json<Vec<User>>), ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let users = user_manager
        .insert_users(input.into_iter().map(|user| (user.name, user.email)))
        .await?;
    Ok((StatusCode::CREATED, Json(users)))
}

pub async fn update_user(
    State(app_state): State<AppState>,
    Path(user_id): Path<i64>,
    Json(input): Json<UpdateUser>,
) -> Result<Json<User>, ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let updated = user_manager
        .update_user(user_id, input.name.as_deref(), input.email.as_deref())
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(updated))
}

#[cfg(test)]
mod tests {
    use crate::models::UserManager;
    use crate::requests::CreateUser;
    use crate::run::app;
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use http_body_util::BodyExt;
    use serde_json::Value;
    use sqlx::PgPool;
    use tower::ServiceExt;

    fn authed_request() -> axum::http::request::Builder {
        Request::builder().header(header::AUTHORIZATION, "test")
    }

    #[sqlx::test]
    async fn test_get_users(pool: PgPool) {
        UserManager::new(pool.clone())
            .insert_users([("user1", "user1@email.com"), ("user2", "user2@email.com")])
            .await
            .unwrap();
        let app = app(pool);

        let response = app
            .oneshot(authed_request().uri("/users").body(Body::empty()).unwrap())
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
            .oneshot(authed_request().uri("/users").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body[..], b"[]");
    }

    #[sqlx::test]
    async fn test_get_users_without_token(pool: PgPool) {
        let response = app(pool)
            .oneshot(
                Request::builder()
                    .uri("/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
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
                authed_request()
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
                authed_request()
                    .uri("/users/9999999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[sqlx::test]
    async fn test_create_user(pool: PgPool) {
        let user_manager = UserManager::new(pool.clone());
        assert!(user_manager.get_users().await.unwrap().is_empty());

        let payload = CreateUser {
            name: "foo".to_string(),
            email: "foo@email.com".to_string(),
        };
        let json_body = serde_json::to_string(&payload).unwrap();

        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri("/users")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json_body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(user_manager.get_users().await.unwrap().len(), 1);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["name"], "foo");
        assert_eq!(body["email"], "foo@email.com");
    }

    #[sqlx::test]
    async fn test_create_user_duplicate_email(pool: PgPool) {
        let user_manager = UserManager::new(pool.clone());
        user_manager
            .insert_user("foo", "foo@email.com")
            .await
            .unwrap();

        let body = serde_json::json!({"name": "bar", "email": "foo@email.com"});
        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri("/users")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(user_manager.get_users().await.unwrap().len(), 1);
    }

    #[sqlx::test]
    async fn test_update_user(pool: PgPool) {
        let user_manager = UserManager::new(pool.clone());
        let user = user_manager
            .insert_user("foo", "foo@email.com")
            .await
            .unwrap();

        let body = serde_json::json!({"name": "foo1"}).to_string();
        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri(format!("/users/{}", user.id))
                    .method("PATCH")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["id"], user.id);
        assert_eq!(value["name"], "foo1");
        assert_eq!(value["email"], user.email);
    }

    #[sqlx::test]
    async fn test_update_user_not_found(pool: PgPool) {
        let body = serde_json::json!({"name": "foo1"}).to_string();
        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri("/users/999999")
                    .method("PATCH")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[sqlx::test]
    async fn test_bulk_create_user(pool: PgPool) {
        let body = serde_json::json!([
            {"name": "foo", "email": "foo@email.com"},
            {"name": "foo1", "email": "foo1@email.com"},
        ])
        .to_string();

        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri("/users/bulk-create")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let users: Vec<Value> = serde_json::from_slice(&body).unwrap();
        assert_eq!(users.len(), 2);
        assert_eq!(users[0]["name"], "foo");
        assert_eq!(users[0]["email"], "foo@email.com");
        assert_eq!(users[1]["name"], "foo1");
        assert_eq!(users[1]["email"], "foo1@email.com");
    }

    #[sqlx::test]
    async fn test_bulk_create_user_duplicate_email(pool: PgPool) {
        let user_manager = UserManager::new(pool.clone());
        let body = serde_json::json!([
            {"name": "foo", "email": "foo@email.com"},
            {"name": "bar", "email": "FOO@email.com"},
        ])
        .to_string();

        let response = app(pool)
            .oneshot(
                authed_request()
                    .uri("/users/bulk-create")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert!(user_manager.get_users().await.unwrap().is_empty());
    }
}
