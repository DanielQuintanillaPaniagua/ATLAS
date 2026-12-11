use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::appointments::repository;

#[derive(Deserialize)]
pub struct NewAppointmentForm {
    pub patient_id: String,
    pub scheduled_start: String,
    pub reason: String,
}

/// Endpoint GET /api/appointments
pub async fn list_appointments_html(State(pool): State<SqlitePool>) -> Html<String> {
    let appointments = sqlx::query!(
        r#"
        SELECT a.id, a.scheduled_start, a.reason, a.status, p.name as patient_name
        FROM appointments a
        JOIN patients p ON a.patient_id = p.id
        ORDER BY a.scheduled_start ASC
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    // --- NUEVO: Buscar todos los pacientes para el desplegable ---
    let patients = sqlx::query!("SELECT id, name FROM patients")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut html = String::from(
        "<table class='appointment-table'><thead><tr><th>Hora</th><th>Paciente</th><th>Motivo</th><th>Estado</th></tr></thead><tbody>",
    );

    if appointments.is_empty() {
        html.push_str(
            "<tr><td colspan='4' style='text-align:center;'>No hay citas agendadas.</td></tr>",
        );
    } else {
        for a in appointments {
            let (status_class, status_text) = if a.status == "pending" {
                ("status-pending", "Pendiente")
            } else {
                ("status-completed", "Completada")
            };

            html.push_str(&format!(
                r#"<tr>
                    <td><strong>{}</strong></td>
                    <td>{}</td>
                    <td>{}</td>
                    <td><span class='{}'>{}</span></td>
                </tr>"#,
                a.scheduled_start, a.patient_name, a.reason, status_class, status_text
            ));
        }
    }
    html.push_str("</tbody></table>");

    // --- NUEVO: Inyectar las opciones de pacientes (usando HTMX out-of-band) ---
    // Usamos hx-swap-oob para inyectar las opciones en el <select> del formulario
    let mut options = String::new();
    for p in patients {
        options.push_str(&format!("<option value='{}'>{}</option>", p.id, p.name));
    }

    // El div oculto con hx-swap-oob actualiza el select sin recargar la página
    html.push_str(&format!(
        "<div id='patient-options' hx-swap-oob='innerHTML'>{}</div>",
        options
    ));

    Html(html)
}

/// Endpoint POST /api/appointments
pub async fn create_appointment(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewAppointmentForm>,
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

    let result = repository::create_appointment(
        &pool,
        &org_id,
        &payload.patient_id,
        &payload.scheduled_start,
        &payload.reason,
    )
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "appointmentCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear cita: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
