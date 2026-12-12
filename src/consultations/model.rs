use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Consultation {
    pub id: String,
    pub organization_id: String,
    pub patient_id: String,
    pub veterinarian_id: String,
    pub consultation_date: String,
    pub reason: String,
    pub diagnosis: Option<String>,
    pub weight: Option<f64>,
    pub notes: Option<String>,
    pub created_at: String,
}
