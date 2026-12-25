use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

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
) -> Response {
    let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await;

    let org_id = match org_row {
        Ok(row) => row.id,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error: No hay organizaciones",
            )
                .into_response();
        }
    };

    let price = payload.price.parse::<f64>().unwrap_or(0.0);
    let stock = payload.stock.parse::<i64>().unwrap_or(0);
    let min_stock = payload.min_stock.parse::<i64>().unwrap_or(5);

    let result = repository::create_product(
        &pool,
        &org_id,
        &payload.name,
        &payload.category,
        price,
        stock,
        min_stock,
        None, // expiration_date por ahora
    )
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "productCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear producto: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
