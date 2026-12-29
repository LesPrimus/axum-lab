use crate::api_error::ApiError;
use crate::models::{User, UserManager};
use crate::password::PasswordHash;
use crate::requests::{BulkCreateUser, CreateUser, UpdateUser};
use crate::state::AppState;
use crate::validators::ValidateJson;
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
    ValidateJson(input): ValidateJson<CreateUser>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let user_manager = UserManager::new(app_state.pool);
    let password_hash = PasswordHash::new(input.password).await?;
    let user = user_manager
        .insert_user(input.name, input.email, Some(&password_hash))
        .await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn create_users(
    State(app_state): State<AppState>,
    ValidateJson(input): ValidateJson<Vec<BulkCreateUser>>,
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
    ValidateJson(input): ValidateJson<UpdateUser>,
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
    use crate::run::app;
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use sqlx::PgPool;
    use tower::ServiceExt;

    const PASSWORD: &str = "correct horse battery";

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
            .insert_user("foo", "foo@email.com", None)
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

        let json_body =
            json!({"name": "foo", "email": "foo@email.com", "password": PASSWORD}).to_string();

        let response = app(pool.clone())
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
        assert!(body.get("password").is_none());
        assert!(body.get("password_hash").is_none());

        let stored = sqlx::query_scalar!("SELECT password_hash FROM users")
            .fetch_one(&pool)
            .await
            .unwrap()
            .unwrap();
        assert!(stored.starts_with("$argon2id$"));
    }

    #[sqlx::test]
    async fn test_create_user_duplicate_email(pool: PgPool) {
        let user_manager = UserManager::new(pool.clone());
        user_manager
            .insert_user("foo", "foo@email.com", None)
            .await
            .unwrap();

        let body =
            serde_json::json!({"name": "bar", "email": "foo@email.com", "password": PASSWORD});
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
            .insert_user("foo", "foo@email.com", None)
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

    async fn send_json(pool: PgPool, method: &str, uri: &str, body: Value) -> (StatusCode, String) {
        let response = app(pool)
            .oneshot(
                authed_request()
                    .method(method)
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[sqlx::test]
    async fn test_create_user_invalid(pool: PgPool) {
        let too_long = "x".repeat(101);
        for (name, email, expected) in [
            ("", "foo@email.com", "name: must not be blank"),
            ("   ", "foo@email.com", "name: must not be blank"),
            (
                &too_long,
                "foo@email.com",
                "name: must be at most 100 characters",
            ),
            ("foo", "nope", "email: must be a valid email"),
        ] {
            let body = json!({"name": name, "email": email, "password": PASSWORD});
            let (status, body) = send_json(pool.clone(), "POST", "/users", body).await;

            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(body, expected);
        }
        assert!(UserManager::new(pool).get_users().await.unwrap().is_empty());
    }

    #[sqlx::test]
    async fn test_create_user_invalid_password(pool: PgPool) {
        for password in ["x".repeat(11), "x".repeat(129)] {
            let body = json!({"name": "foo", "email": "foo@email.com", "password": password});
            let (status, body) = send_json(pool.clone(), "POST", "/users", body).await;

            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            // An exact match also proves the password isn't echoed back.
            assert_eq!(body, "password: must be 12 to 128 characters");
        }
        assert!(UserManager::new(pool).get_users().await.unwrap().is_empty());
    }

    #[sqlx::test]
    async fn test_bulk_create_user_invalid(pool: PgPool) {
        let body = json!([
            {"name": "foo", "email": "foo@email.com"},
            {"name": "bar", "email": "nope"},
        ]);
        let (status, body) = send_json(pool.clone(), "POST", "/users/bulk-create", body).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body.contains("[1].email: must be a valid email"), "{body}");
        assert!(UserManager::new(pool).get_users().await.unwrap().is_empty());
    }

    #[sqlx::test]
    async fn test_update_user_invalid(pool: PgPool) {
        let manager = UserManager::new(pool.clone());
        let user = manager
            .insert_user("foo", "foo@email.com", None)
            .await
            .unwrap();
        let uri = format!("/users/{}", user.id);

        for (body, expected) in [
            (json!({"name": " "}), "name: must not be blank"),
            (json!({"email": "nope"}), "email: must be a valid email"),
        ] {
            let (status, body) = send_json(pool.clone(), "PATCH", &uri, body).await;

            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(body, expected);
        }
        assert_eq!(manager.get_user(user.id).await.unwrap(), Some(user));
    }
}
