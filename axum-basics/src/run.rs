use crate::middleware::auth_middleware;
use crate::routes::{create_user, create_users, get_user, get_users, health, update_user};
use crate::state::AppState;
use axum::Router;
use axum::routing::{get, post};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

fn protected_endpoints(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/users", get(get_users).post(create_user))
        .route("/users/bulk-create", post(create_users))
        .route("/users/{user_id}", get(get_user).patch(update_user))
        .route_layer(axum::middleware::from_fn_with_state(state, auth_middleware))
}

pub fn app(pool: PgPool) -> Router {
    let state = AppState::new(pool);
    Router::new()
        .merge(protected_endpoints(state.clone()))
        .route("/", get(health))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub async fn run(database_url: impl AsRef<str>, address: impl AsRef<str>) {
    let pool = PgPool::connect(database_url.as_ref())
        .await
        .expect("Unable to connect to postgres");

    let app = app(pool);

    let address = address.as_ref();
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap_or_else(|e| panic!("Unable to bind to {address}: {e}"));

    axum::serve(listener, app)
        .await
        .expect("Unable to run the server");
}
