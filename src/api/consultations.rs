use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::consultations::repository;

#[derive(Deserialize)]
pub struct NewConsultationForm {
    pub patient_id: String,
    pub reason: String,
    pub diagnosis: String,
    pub weight: String,
    pub notes: String,
}

/// Endpoint GET /api/consultations
pub async fn list_consultations_html(State(pool): State<SqlitePool>) -> Html<String> {
    let consultations = sqlx::query!(
        r#"
        SELECT c.id, c.consultation_date, c.reason, c.diagnosis, p.name as patient_name
        FROM consultations c
        JOIN patients p ON c.patient_id = p.id
        ORDER BY c.consultation_date DESC
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='consultation-table'><thead><tr><th>Fecha</th><th>Paciente</th><th>Motivo</th><th>Diagnóstico</th></tr></thead><tbody>",
    );

    if consultations.is_empty() {
        html.push_str("<tr><td colspan='4' style='text-align:center;'>No hay consultas registradas.</td></tr>");
    } else {
        for c in consultations {
            let diag = c.diagnosis.unwrap_or_else(|| "-".to_string());
            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td>
                    <td><strong>{}</strong></td>
                    <td>{}</td>
                    <td>{}</td>
                </tr>"#,
                c.consultation_date,
                escape(&c.patient_name),
                escape(&c.reason),
                escape(&diag)
            ));
        }
    }
    html.push_str("</tbody></table>");

    // --- TRUCO OOB PARA EL DESPLEGABLE ---
    let patients = sqlx::query!("SELECT id, name FROM patients")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut options = String::new();
    for p in patients {
        options.push_str(&format!(
            "<option value='{}'>{}</option>",
            p.id,
            escape(&p.name)
        ));
    }

    html.push_str(&format!(
        "<div id='patient-options' hx-swap-oob='innerHTML'>{}</div>",
        options
    ));

    Html(html)
}

/// Endpoint POST /api/consultations
pub async fn create_consultation(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewConsultationForm>,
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

    let vet_row = sqlx::query!("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await;

    let vet_id = match vet_row {
        Ok(row) => row.id,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error: No hay veterinario",
            )
                .into_response();
        }
    };

    let weight_val = payload.weight.parse::<f64>().ok();

    let result = repository::create_consultation(
        &pool,
        &org_id,
        &payload.patient_id,
        &vet_id,
        &payload.reason,
        Some(&payload.diagnosis),
        weight_val,
        Some(&payload.notes),
    )
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "consultationCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear consulta: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
