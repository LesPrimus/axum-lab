//! The queries behind the tools. Claude never writes SQL: it only picks one of these and its
//! arguments. Columns are listed by hand, so `password_hash` never leaves the database.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

/// Keeps tool results, and so the number of tokens, small.
const MAX_ROWS: i64 = 50;

pub struct Db {
    pool: PgPool,
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub total: i64,
    pub rows: Vec<T>,
}

#[derive(Debug, Serialize)]
pub struct UserRow {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TodoRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub title: String,
    pub completed: bool,
}

impl Db {
    #[cfg(test)]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Connects with read-only transactions, so that postgres itself refuses a write.
    pub async fn connect_read_only(url: &str) -> Result<Self, sqlx::Error> {
        let options = url
            .parse::<PgConnectOptions>()?
            .options([("default_transaction_read_only", "on")]);
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect_with(options)
            .await?;
        Ok(Self { pool })
    }

    pub async fn find_users(&self, search: Option<&str>) -> Result<Page<UserRow>, sqlx::Error> {
        let total = sqlx::query_scalar!(
            r#"
            SELECT count(*) AS "count!" FROM users
            WHERE $1::text IS NULL
               OR strpos(lower(name), lower($1)) > 0
               OR strpos(lower(email::text), lower($1)) > 0
            "#,
            search,
        )
        .fetch_one(&self.pool)
        .await?;
        let rows = sqlx::query_as!(
            UserRow,
            r#"
            SELECT id, name, email, created_at FROM users
            WHERE $1::text IS NULL
               OR strpos(lower(name), lower($1)) > 0
               OR strpos(lower(email::text), lower($1)) > 0
            ORDER BY id DESC
            LIMIT $2
            "#,
            search,
            MAX_ROWS,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(Page { total, rows })
    }

    /// Both days are inclusive, in UTC.
    pub async fn count_signups(
        &self,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
    ) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"
            SELECT count(*) AS "count!" FROM users
            WHERE ($1::date IS NULL OR (created_at AT TIME ZONE 'UTC')::date >= $1)
              AND ($2::date IS NULL OR (created_at AT TIME ZONE 'UTC')::date <= $2)
            "#,
            from,
            to,
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn list_todos(
        &self,
        user_id: Option<i64>,
        completed: Option<bool>,
    ) -> Result<Page<TodoRow>, sqlx::Error> {
        let total = sqlx::query_scalar!(
            r#"
            SELECT count(*) AS "count!" FROM todos
            WHERE ($1::bigint IS NULL OR user_id = $1)
              AND ($2::boolean IS NULL OR completed = $2)
            "#,
            user_id,
            completed,
        )
        .fetch_one(&self.pool)
        .await?;
        let rows = sqlx::query_as!(
            TodoRow,
            r#"
            SELECT t.id, t.user_id, u.name AS user_name, t.title, t.completed
            FROM todos t
            JOIN users u ON u.id = t.user_id
            WHERE ($1::bigint IS NULL OR t.user_id = $1)
              AND ($2::boolean IS NULL OR t.completed = $2)
            ORDER BY t.id DESC
            LIMIT $3
            "#,
            user_id,
            completed,
            MAX_ROWS,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(Page { total, rows })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: &str = include_str!("../seed.sql");

    #[sqlx::test(migrations = "../axum-basics/migrations")]
    async fn queries_filter_the_seed_data(pool: PgPool) {
        sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
        let db = Db::new(pool);

        assert_eq!(db.find_users(None).await.unwrap().total, 4);
        let found = db.find_users(Some("ADA")).await.unwrap();
        assert_eq!(found.total, 1);
        let ada = &found.rows[0];
        assert_eq!(ada.name, "Ada Lovelace");

        assert_eq!(db.count_signups(None, None).await.unwrap(), 4);
        let day = Some(ada.created_at.date_naive());
        assert_eq!(db.count_signups(day, day).await.unwrap(), 1);

        assert_eq!(db.list_todos(None, None).await.unwrap().total, 6);
        let open = db.list_todos(Some(ada.id), Some(false)).await.unwrap();
        assert_eq!(open.total, 2);
        assert!(
            open.rows
                .iter()
                .all(|t| t.user_id == ada.id && !t.completed)
        );
    }

    #[tokio::test]
    async fn the_connection_refuses_writes() {
        dotenvy::dotenv().ok();
        let db = Db::connect_read_only(&std::env::var("DATABASE_URL").unwrap())
            .await
            .unwrap();
        // Matches no row, so it would be harmless even if it were allowed.
        let error = sqlx::raw_sql("DELETE FROM users WHERE false")
            .execute(&db.pool)
            .await
            .unwrap_err();
        // 25006: read_only_sql_transaction
        assert_eq!(error.as_database_error().unwrap().code().unwrap(), "25006");
    }
}
