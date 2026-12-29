mod api_error;
mod middleware;
mod models;
mod password;
mod requests;
mod routes;
mod run;
mod state;
mod validators;

use crate::run::run;
use tracing_subscriber::EnvFilter;

const SERVER_ADDRESS: &str = "127.0.0.1:9090";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,axum_basics=debug,tower_http=debug")),
        )
        .init();

    let db_url = std::env::var("DATABASE_URL").expect("No DATABASE_URL found in .env");

    run(db_url, SERVER_ADDRESS).await;
    Ok(())
}
