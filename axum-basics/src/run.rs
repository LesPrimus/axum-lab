use crate::state::AppState;
use axum::Router;
use sqlx::PgPool;

pub fn app(state: AppState) -> Router {
    Router::new().with_state(state)
}

pub async fn run(database_url: impl AsRef<str>, address: impl AsRef<str>) {
    let pool = PgPool::connect(database_url.as_ref())
        .await
        .expect("Unable to connect to postgres");

    let state = AppState::new(pool);
    let app = app(state);

    let address = address.as_ref();
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap_or_else(|e| panic!("Unable to bind to {address}: {e}"));

    axum::serve(listener, app)
        .await
        .expect("Unable to run the server");
}
