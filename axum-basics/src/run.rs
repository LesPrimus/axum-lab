use crate::routes::{create_user, get_user, get_users, health};
use crate::state::AppState;
use axum::Router;
use axum::routing::get;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub fn app(pool: PgPool) -> Router {
    let state = AppState::new(pool);
    Router::new()
        .route("/", get(health))
        .route("/users", get(get_users).post(create_user))
        .route("/users/{user_id}", get(get_user))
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
