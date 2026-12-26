use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

pub enum ApiResponse<T> {
    Ok,
    Created(T),
    List(Vec<T>),
    Retrieve(T),
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        match self {
            Self::Ok => StatusCode::OK.into_response(),
            Self::Created(data) => (StatusCode::CREATED, Json(data)).into_response(),
            Self::List(data) => Json(data).into_response(),
            Self::Retrieve(data) => Json(data).into_response(),
        }
    }
}
