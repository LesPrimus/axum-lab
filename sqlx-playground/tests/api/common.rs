use sqlx::PgPool;
use tokio::net::TcpListener;

pub struct TestApp {
    pub address: String,
    // No test reads the pool yet; drop this once one does.
    #[allow(dead_code)]
    pub db_pool: PgPool,
}

/// Starts the app on a random free port, backed by the database that
/// `#[sqlx::test]` created for the calling test.
pub async fn spawn_app(pool: PgPool) -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind a random port");
    let port = listener.local_addr().unwrap().port();

    tokio::spawn(sqlx_playground::run(listener, pool.clone()));

    TestApp {
        address: format!("http://127.0.0.1:{port}"),
        db_pool: pool,
    }
}
