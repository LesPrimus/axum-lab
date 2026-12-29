use crate::password::HashError;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use validator::ValidationErrors;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Not Found.")]
    NotFound,

    #[error("Invalid json: {0}")]
    Json(#[from] JsonRejection),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("validation failed: {0}")]
    Validation(#[from] ValidationErrors),

    #[error("password error: {0}")]
    Password(#[from] HashError),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND.into_response(),
            Self::Database(sqlx::Error::Database(e)) if e.is_unique_violation() => {
                StatusCode::CONFLICT.into_response()
            }
            Self::Database(e) => {
                tracing::error!("database error: {e}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            Self::Password(e) => {
                tracing::error!("password error: {e}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            Self::Json(rejection) => rejection.into_response(),
            Self::Validation(e) => {
                (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()).into_response()
            }
        }
    }
}
