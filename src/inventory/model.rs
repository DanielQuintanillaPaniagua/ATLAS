use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Product {
    pub id: String,
    pub organization_id: String,
    pub name: String,
    pub category: String,
    pub sku: Option<String>,
    pub price: f64,
    pub stock: i64,
    pub min_stock: i64,
    pub expiration_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}
