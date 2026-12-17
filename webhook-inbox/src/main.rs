use anyhow::Context;
use sqlx::postgres::PgPoolOptions;
use webhook_inbox::{app, models::AppState};

const DATABASE_URL: &str = "DATABASE_URL";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var(DATABASE_URL).with_context(|| format!("{DATABASE_URL} env not found"))?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("Unable to connect to Postgres")?;

    sqlx::migrate!()
        .run(&pool)
        .await
        .context("Unable to run migrations")?;

    let app_state = AppState::new(pool);

    let app = app(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8989")
        .await
        .context("failed to bind 127.0.0.1:8989")?;

    axum::serve(listener, app).await.context("Server error")?;
    Ok(())
}
