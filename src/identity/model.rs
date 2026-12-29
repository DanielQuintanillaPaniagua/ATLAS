use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub status: String,
    pub role: String,
    pub must_change_password: bool,
    pub email_verified_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}
