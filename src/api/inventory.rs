use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::error::AppError;
use crate::api::validation::{money, quantity, required};
use crate::inventory::repository;

#[derive(Deserialize)]
pub struct NewProductForm {
    pub name: String,
    pub category: String,
    pub price: String,
    pub stock: String,
    pub min_stock: String,
}

/// Endpoint GET /api/inventory
pub async fn list_inventory_html(State(pool): State<SqlitePool>) -> Html<String> {
    let products = sqlx::query!(
        "SELECT id, name, category, price, stock, min_stock FROM products ORDER BY name ASC"
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Producto</th><th>Categoría</th><th>Precio</th><th>Stock</th><th>Estado</th></tr></thead><tbody>",
    );

    if products.is_empty() {
        html.push_str("<tr><td colspan='5' style='text-align:center;'>No hay productos registrados.</td></tr>");
    } else {
        for p in products {
            // Alerta visual si el stock es menor o igual al mínimo
            let (status_class, status_text) = if p.stock <= p.min_stock {
                ("status-pending", "Stock Bajo")
            } else {
                ("status-completed", "Disponible")
            };

            html.push_str(&format!(
                r#"<tr>
                    <td><strong>{}</strong></td>
                    <td>{}</td>
                    <td>${:.2}</td>
                    <td>{} und.</td>
                    <td><span class='{}'>{}</span></td>
                </tr>"#,
                escape(&p.name),
                escape(&p.category),
                p.price,
                p.stock,
                status_class,
                status_text
            ));
        }
    }
    html.push_str("</tbody></table>");
    Html(html)
}

/// Endpoint POST /api/inventory
pub async fn create_product(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewProductForm>,
) -> Result<Response, AppError> {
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
