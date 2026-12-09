use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Patient {
    pub id: String,
    pub organization_id: String,
    pub name: String,
    pub species_id: String,
    pub breed: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub weight: Option<f64>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}
