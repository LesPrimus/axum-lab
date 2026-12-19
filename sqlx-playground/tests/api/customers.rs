use crate::common::spawn_app;
use reqwest::StatusCode;
use sqlx::PgPool;
use sqlx_playground::models::Customer;

#[sqlx::test(fixtures("../fixtures/customer.sql"))]
async fn list_customers(pool: PgPool) {
    let app = spawn_app(pool).await;

    let response = reqwest::get(format!("{}/customers", app.address))
        .await
        .expect("Failed to execute request");

    assert_eq!(response.status(), StatusCode::OK);
    let customers: Vec<Customer> = response.json().await.expect("Unable to retrieve customers");
    assert_eq!(customers.len(), 3);
    assert_eq!(customers[0].email, "busy1@example.com");
}
