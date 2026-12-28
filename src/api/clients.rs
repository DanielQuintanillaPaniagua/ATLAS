use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::clients::repository;

#[derive(Deserialize)]
pub struct NewClientForm {
    pub full_name: String,
    pub phone: String,
    pub email: String,
}

/// Endpoint POST /api/clients
pub async fn create_client(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewClientForm>,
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

    let result = repository::create_client(
        &pool,
        &org_id,
        &payload.full_name,
        Some(&payload.phone),
        Some(&payload.email),
    )
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "clientCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear dueño: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
/// Endpoint GET /api/clients/:id
pub async fn get_client(
    axum::extract::Path(id): axum::extract::Path<String>,
    State(pool): State<SqlitePool>,
) -> Html<String> {
    let client_id = id;

    // Buscamos al cliente y también sus mascotas asociadas
    let c = sqlx::query!("SELECT * FROM clients WHERE id = ?", client_id)
        .fetch_one(&pool)
        .await;

    match c {
        Ok(client) => {
            let phone = client.phone.unwrap_or_else(|| "-".to_string());
            let email = client.email.unwrap_or_else(|| "-".to_string());

            let html = format!(
                r#"
                <div style="padding: 1rem;">
                    <h2 style="margin-bottom: 1rem; color: #1a233a;">{}</h2>
                    <p><strong>ID:</strong> {}</p>
                    <p><strong>Teléfono:</strong> {}</p>
                    <p><strong>Email:</strong> {}</p>
                </div>
                "#,
                escape(&client.full_name),
                client.id,
                escape(&phone),
                escape(&email)
            );
            Html(html)
        }
        Err(_) => Html("<p>Dueño no encontrado</p>".to_string()),
    }
}
