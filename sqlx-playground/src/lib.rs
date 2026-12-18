use anyhow::Context;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub mod models;

const DATABASE_URL: &str = "DATABASE_URL";

pub async fn connect() -> anyhow::Result<PgPool> {
    let db_url =
        std::env::var(DATABASE_URL).with_context(|| format!("{DATABASE_URL} not found"))?;

    let pool = PgPoolOptions::new()
        .connect(&db_url)
        .await
        .context("Unable to connect to postgres")?;
    Ok(pool)
}
