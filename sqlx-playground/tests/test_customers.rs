use sqlx::PgPool;

#[sqlx::test(fixtures("customer"))]
async fn get_customer(pool: PgPool) -> sqlx::Result<()> {
    let customer = sqlx::query!(
        "SELECT id, email, name FROM customers WHERE name = $1",
        "Busy1"
    )
    .fetch_all(&pool)
    .await?;

    dbg!(customer);
    Ok(())
}

#[derive(Debug)]
struct InsertSummary {
    id: i64,
    email: String,
}

#[sqlx::test]
async fn set_customer(pool: PgPool) -> sqlx::Result<()> {
    let new = sqlx::query_as!(
        InsertSummary,
        "INSERT into customers (email, name, plan)
        VALUES ($1, $2, $3) RETURNING id, email",
        "foo@email.com",
        "foo",
        "free"
    )
    .fetch_one(&pool)
    .await?;

    dbg!(new);
    Ok(())
}
