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
