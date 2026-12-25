use crate::models::{User, UserManager};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

pub async fn get_users(State(app_state): State<AppState>) -> Result<Json<Vec<User>>, StatusCode> {
    let user_manager = UserManager::new(app_state.pool.clone());
    match user_manager.get_users().await {
        Ok(users) => Ok(Json(users)),
        Err(e) => {
            eprintln!("get_users: {e}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
