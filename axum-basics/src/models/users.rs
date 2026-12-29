use crate::password::PasswordHash;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;

pub struct UserManager {
    pool: PgPool,
}

impl UserManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_user(&self, user_id: i64) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, name, email, created_at FROM users WHERE id = $1;
            "#,
            user_id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(user)
    }

    pub async fn get_users(&self) -> Result<Vec<User>, sqlx::Error> {
        let users = sqlx::query_as!(
            User,
            r#"
            SELECT id, name, email, created_at FROM users ORDER BY id
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(users)
    }

    pub async fn insert_user(
        &self,
        name: impl AsRef<str>,
        email: impl AsRef<str>,
        password_hash: Option<&PasswordHash>,
    ) -> Result<User, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (name, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING id, name, email, created_at
            "#,
            name.as_ref(),
            email.as_ref(),
            password_hash.map(PasswordHash::as_str),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(user)
    }

    pub async fn insert_users<N, E>(
        &self,
        users: impl IntoIterator<Item = (N, E)>,
    ) -> Result<Vec<User>, sqlx::Error>
    where
        N: AsRef<str>,
        E: AsRef<str>,
    {
        let pairs: Vec<_> = users.into_iter().collect();
        let (names, emails): (Vec<&str>, Vec<&str>) =
            pairs.iter().map(|(n, e)| (n.as_ref(), e.as_ref())).unzip();

        let users = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (name, email)
            SELECT * FROM UNNEST($1::text[], $2::text[])
            RETURNING id, name, email, created_at;
            "#,
            &names[..] as &[&str],
            &emails[..] as &[&str],
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(users)
    }

    pub async fn update_user(
        &self,
        user_id: i64,
        name: Option<impl AsRef<str>>,
        email: Option<impl AsRef<str>>,
    ) -> Result<Option<User>, sqlx::Error> {
        let name = name.as_ref().map(|item| item.as_ref());
        let email = email.as_ref().map(|item| item.as_ref());
        let updated = sqlx::query_as!(
            User,
            r#"
            UPDATE users
            SET name = COALESCE($2, name),
                email = COALESCE($3, email)
            WHERE id = $1
            RETURNING id, name, email, created_at
            "#,
            user_id,
            name,
            email,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(updated)
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::User;
    use crate::models::UserManager;
    use sqlx::PgPool;

    fn project<'a, T>(
        users: impl IntoIterator<Item = &'a User>,
        f: impl FnMut(&'a User) -> T,
    ) -> Vec<T> {
        users.into_iter().map(f).collect()
    }

    fn get_fields<'a>(users: impl IntoIterator<Item = &'a User>) -> Vec<(&'a str, &'a str)> {
        project(users, |user| (user.name.as_str(), user.email.as_str()))
    }

    #[sqlx::test]
    async fn test_get_user_success(pool: PgPool) {
        let manager = UserManager::new(pool);
        let user = manager
            .insert_user("foo", "foo@email.com", None)
            .await
            .unwrap();

        let fetched_user = manager.get_user(user.id).await.unwrap().unwrap();

        assert_eq!(user, fetched_user);
    }

    #[sqlx::test]
    async fn test_get_user_not_exists(pool: PgPool) {
        let manager = UserManager::new(pool);

        let fetched_user = manager.get_user(9999999).await.unwrap();
        assert!(fetched_user.is_none());
    }

    #[sqlx::test]
    async fn test_create_user(pool: PgPool) {
        let manager = UserManager::new(pool);
        let user = manager
            .insert_user("name", "name@email.com", None)
            .await
            .unwrap();
        assert_eq!(user.name, "name");
        assert_eq!(user.email, "name@email.com");
    }

    #[sqlx::test]
    async fn test_get_users(pool: PgPool) {
        let manager = UserManager::new(pool);
        let user1 = manager
            .insert_user("user1", "user1@email.com", None)
            .await
            .unwrap();
        let user2 = manager
            .insert_user("user2", "user2@email.com", None)
            .await
            .unwrap();

        let users = manager.get_users().await.unwrap();

        assert_eq!(
            get_fields(&users),
            [("user1", "user1@email.com"), ("user2", "user2@email.com")]
        );
        assert_eq!(users, [user1, user2]);
    }

    #[sqlx::test]
    async fn test_create_users(pool: PgPool) {
        let manager = UserManager::new(pool);
        let pairs = [
            ("user1".to_string(), "user1@email.com"),
            ("user2".to_string(), "user2@email.com"),
            ("user3".to_string(), "user3@email.com"),
        ];

        let mut users = manager.insert_users(pairs).await.unwrap();
        users.sort_by_key(|user| user.id);

        assert_eq!(
            get_fields(&users),
            [
                ("user1", "user1@email.com"),
                ("user2", "user2@email.com"),
                ("user3", "user3@email.com"),
            ]
        );
        assert_eq!(manager.get_users().await.unwrap(), users);
    }

    #[sqlx::test]
    async fn test_create_users_empty(pool: PgPool) {
        let manager = UserManager::new(pool);

        let users = manager
            .insert_users(Vec::<(&str, &str)>::new())
            .await
            .unwrap();

        assert!(users.is_empty());
    }

    #[sqlx::test]
    async fn test_create_users_duplicate_email_inserts_nothing(pool: PgPool) {
        let manager = UserManager::new(pool);

        let result = manager
            .insert_users([("user1", "same@email.com"), ("user2", "SAME@email.com")])
            .await;
        assert!(result.is_err());
        assert!(manager.get_users().await.unwrap().is_empty());
    }
}
