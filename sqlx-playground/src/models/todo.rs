use sqlx::{PgExecutor, PgPool};

#[derive(Debug)]
pub struct Todo {
    pub id: i64,
    pub description: String,
    pub done: bool,
}

#[derive(Debug)]
pub struct TodoManager {
    pool: PgPool,
}

impl TodoManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, id: i64) -> anyhow::Result<Option<Todo>> {
        let todo = sqlx::query_as!(
            Todo,
            r#"
            SELECT id, description, done FROM todos WHERE id = $1;
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(todo)
    }

    pub async fn get_all(&self) -> anyhow::Result<Vec<Todo>> {
        let entries = sqlx::query_as!(
            Todo,
            r#"
            SELECT id, description, done FROM todos;
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(entries)
    }

    pub async fn add(
        &self,
        id: i64,
        description: impl AsRef<str>,
        done: bool,
    ) -> anyhow::Result<Todo> {
        Self::_insert(&self.pool, id, description, done).await
    }

    pub async fn add_with_explicit_rollback(
        &self,
        id: i64,
        description: impl AsRef<str>,
        done: bool,
    ) -> anyhow::Result<Todo> {
        let mut transaction = self.pool.begin().await?;
        let todo = Self::_insert(&mut *transaction, id, description, done).await?;
        transaction.rollback().await?;
        Ok(todo)
    }

    pub async fn add_with_implicit_rollback(
        &self,
        id: i64,
        description: impl AsRef<str>,
        done: bool,
    ) -> anyhow::Result<()> {
        let mut transaction = self.pool.begin().await?;
        Self::_insert(&mut *transaction, id, description, done).await?;
        Ok(())
    }

    pub async fn remove(&self, id: i64) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            DELETE FROM todos WHERE id = $1;
            "#,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn _insert<'e>(
        executor: impl PgExecutor<'e>,
        id: i64,
        description: impl AsRef<str>,
        done: bool,
    ) -> anyhow::Result<Todo> {
        let entry = sqlx::query_as!(
            Todo,
            r#"
            INSERT INTO todos (id, description, done)
            VALUES ($1, $2, $3)
            RETURNING id, description, done
            "#,
            id,
            description.as_ref(),
            done,
        )
        .fetch_one(executor)
        .await?;
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test(fixtures("todos"))]
    async fn test_get(pool: PgPool) {
        let manager = TodoManager::new(pool);
        let todos = manager.get_all().await.expect("Unable to retrieve todos");
        dbg!(todos);
    }
}
