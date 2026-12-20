use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::auth_middleware::get_user_from_cookie;
use crate::finance::repository;

#[derive(Deserialize)]
pub struct NewInvoiceForm {
    pub client_id: String,
    pub amount: String,
}

/// Endpoint GET /api/finance
pub async fn list_invoices_html(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    // Verificar rol
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if !["admin", "vet"].contains(&user.role.as_str()) {
        return (StatusCode::FORBIDDEN, "No tienes acceso a finanzas").into_response();
    }

    let invoices = sqlx::query!(
        r#"
        SELECT i.id, i.amount, i.status, i.created_at, c.full_name as client_name
        FROM invoices i
        JOIN clients c ON i.client_id = c.id
        ORDER BY i.created_at DESC
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Fecha</th><th>Cliente</th><th>Monto</th><th>Estado</th></tr></thead><tbody>",
    );

    if invoices.is_empty() {
        html.push_str(
            "<tr><td colspan='4' style='text-align:center;'>No hay facturas registradas.</td></tr>",
        );
    } else {
        for i in invoices {
            let status_class = if i.status == "pending" {
                "status-pending"
            } else {
                "status-completed"
            };
            let status_text = if i.status == "pending" {
                "Pendiente"
            } else {
                "Pagada"
            };

            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td>
                    <td><strong>{}</strong></td>
                    <td>${:.2}</td>
                    <td><span class='{}'>{}</span></td>
                </tr>"#,
                i.created_at, i.client_name, i.amount, status_class, status_text
            ));
        }
    }
    html.push_str("</tbody></table>");

    // OOB: clientes para el desplegable
    let clients = sqlx::query!("SELECT id, full_name FROM clients")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut options = String::new();
    for c in clients {
        options.push_str(&format!(
            "<option value='{}'>{}</option>",
            c.id, c.full_name
        ));
    }
    html.push_str(&format!(
        "<div id='client-options' hx-swap-oob='innerHTML'>{}</div>",
        options
    ));

    Html(html).into_response()
}

/// Endpoint POST /api/finance
pub async fn create_invoice(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    Form(payload): Form<NewInvoiceForm>,
) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if !["admin", "vet"].contains(&user.role.as_str()) {
        return (
            StatusCode::FORBIDDEN,
            "No tienes permiso para crear facturas",
        )
            .into_response();
    }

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

    let amount = payload.amount.parse::<f64>().unwrap_or(0.0);
    let result = repository::create_invoice(&pool, &org_id, &payload.client_id, amount).await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "invoiceCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear factura: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
