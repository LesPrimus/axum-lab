mod api_response;
mod models;
mod routes;
mod run;
mod state;

use crate::run::run;

const SERVER_ADDRESS: &'static str = "127.0.0.1:9090";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").expect("No DATABASE_URL found in .env");

    run(db_url, SERVER_ADDRESS).await;
    Ok(())
}
