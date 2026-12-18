use sqlx_playground::connect;

const DATABASE_URL: &str = "DATABASE_URL";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let _pool = connect().await?;

    println!("Connected to {DATABASE_URL}");
    Ok(())
}
