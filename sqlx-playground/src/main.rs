use anyhow::Context;
use sqlx::postgres::PgPoolOptions;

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

    let version: String = sqlx::query_scalar("SELECT version()")
        .fetch_one(&pool)
        .await
        .context("Unable to query Postgres")?;

    println!("Connected to {version}");
    Ok(())
}
