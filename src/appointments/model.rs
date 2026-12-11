use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Appointment {
    pub id: String,
    pub organization_id: String,
    pub patient_id: String,
    pub scheduled_start: String,
    pub reason: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}
