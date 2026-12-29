use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::auth_middleware::require_role;
use crate::api::error::AppError;
use crate::api::validation::{money, quantity, required};
use crate::identity::model::User;
use crate::inventory::repository;
use axum::extract::Extension;

#[derive(Deserialize)]
pub struct NewProductForm {
    pub name: String,
    pub category: String,
    pub price: String,
    pub stock: String,
    pub min_stock: String,
}

/// Endpoint POST /api/inventory
pub async fn create_product(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Form(payload): Form<NewProductForm>,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return Ok(denied.into_response());
    }
    let name = required(&payload.name)?;
    let price = money(&payload.price)?;
    let stock = quantity(&payload.stock)?;
    let min_stock = quantity(&payload.min_stock)?;

    let org_id: String = sqlx::query_scalar("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await?;

    repository::create_product(
        &pool,
        &org_id,
        name,
        &payload.category,
        price,
        stock,
        min_stock,
        None, // expiration_date por ahora
    )
    .await?;

    Ok((StatusCode::OK, [("HX-Trigger", "productCreated")]).into_response())
}
