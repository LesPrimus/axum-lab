use sqlx_playground::models::todo::TodoManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // This crate's own .env (DATABASE_URL), wherever cargo is run from.
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();
    // Then the nearest .env walking up from the current directory.
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("No database url");
    let test_id = 1;

    let pool = sqlx::PgPool::connect(&db_url).await?;
    let manager = TodoManager::new(pool);
    manager.remove(1).await?;

    let todo = manager.add_with_explicit_rollback(1, "foo", true).await?;
    dbg!(todo);

    let entries = manager.get_all().await?;
    dbg!(entries);

    Ok(())
}
