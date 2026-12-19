use sqlx::PgPool;

#[sqlx::test(fixtures("customer"))]
async fn get_customer(pool: PgPool) -> sqlx::Result<()> {
    let customers = sqlx::query!(
        "SELECT id, email, name FROM customers WHERE name = $1",
        "Busy1"
    )
    .fetch_all(&pool)
    .await?;

    assert_eq!(customers.len(), 1);
    assert_eq!(customers[0].email, "busy1@example.com");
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

    assert_eq!(new.email, "foo@email.com");

    // Read the row back by the returned id instead of assuming which id it got.
    let saved = sqlx::query!("SELECT name, plan FROM customers WHERE id = $1", new.id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(saved.name, "foo");
    assert_eq!(saved.plan, "free");
    Ok(())
}
