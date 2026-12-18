use chrono::{DateTime, Utc};

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Plan {
    Free,
    Team,
    Business,
}

#[derive(Debug, sqlx::FromRow)]
pub struct Customer {
    pub id: u64,
    pub email: String,
    pub name: String,
    pub plan: Plan,
    pub created_at: DateTime<Utc>,
}
