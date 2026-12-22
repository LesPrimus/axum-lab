use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Plan {
    Free,
    Team,
    Business,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Customer {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub plan: Plan,
    pub created_at: DateTime<Utc>,
}


#[derive(Debug, serde::Deserialize)]
pub struct User {
    pub id: u64,
    pub email: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct Project {
    pub id: u64,
    pub name: String,
}