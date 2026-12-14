use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Invoice {
    pub id: String,
    pub organization_id: String,
    pub client_id: String,
    pub amount: f64,
    pub status: String,
    pub created_at: String,
}
