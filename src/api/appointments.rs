use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::auth_middleware::require_role;
use crate::api::validation::date_time;
use crate::appointments::repository;
use crate::identity::model::User;
use axum::extract::Extension;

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
    let patients = sqlx::query_as::<_, (String, String)>(
        "SELECT id, name FROM patients WHERE archived_at IS NULL",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='appointment-table'><thead><tr><th>Hora</th><th>Paciente</th><th>Motivo</th><th>Estado</th><th>Acciones</th></tr></thead><tbody>",
    );

    if appointments.is_empty() {
        html.push_str(
            "<tr><td colspan='4' style='text-align:center;'>No hay citas agendadas.</td></tr>",
        );
    } else {
        for a in appointments {
            let (status_class, status_text) = match a.status.as_str() {
                "pending" => ("status-pending", "Pendiente"),
                "cancelled" => ("status-pending", "Cancelada"),
                _ => ("status-completed", "Completada"),
            };
            html.push_str(&format!(
    r#"<tr>
        <td><strong>{}</strong></td>
        <td>{}</td>
        <td>{}</td>
        <td><span class='{}'>{}</span></td>
        <td>
            <button hx-post="/api/appointments/{}/complete" 
                    hx-trigger="click" 
                    hx-swap="none" 
                    hx-on::after-request="location.reload()"
                    style="background:#38a169; color:white; border:none; border-radius:4px; padding:0.3rem 0.6rem; cursor:pointer; font-size:0.8rem;">
                ✅ Completar
            </button>
            <button hx-post="/api/appointments/{}/status" 
                    hx-vals='{{"status":"cancelled"}}' 
                    hx-trigger="click" 
                    hx-swap="none"
                    hx-on::after-request="location.reload()"
                    style="background:#e53e3e; color:white; border:none; border-radius:4px; padding:0.3rem 0.6rem; cursor:pointer; font-size:0.8rem;">
                ❌ Cancelar
            </button>
        </td>
    </tr>"#,
    escape(&a.scheduled_start), escape(&a.patient_name), escape(&a.reason), status_class, status_text, a.id, a.id
));
        }
    }
    html.push_str("</tbody></table>");

    // --- NUEVO: Inyectar las opciones de pacientes (usando HTMX out-of-band) ---
    // Usamos hx-swap-oob para inyectar las opciones en el <select> del formulario
    let mut options = String::new();
    for (id, name) in patients {
        options.push_str(&format!(
            "<option value='{}'>{}</option>",
            id,
            escape(&name)
        ));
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

    let start = match date_time(&payload.scheduled_start) {
        Ok(start) => start,
        Err(error) => return error.into_response(),
    };

    let result = repository::create_appointment(
        &pool,
        &org_id,
        &payload.patient_id,
        &start,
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
use axum::extract::Path;

#[derive(Deserialize)]
pub struct UpdateStatusForm {
    pub status: String,
}

/// Endpoint POST /api/appointments/:id/status
pub async fn update_appointment_status(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Form(payload): Form<UpdateStatusForm>,
) -> Response {
    if !["pending", "completed", "cancelled"].contains(&payload.status.as_str()) {
        return (StatusCode::BAD_REQUEST, "Estado no válido").into_response();
    }

    let result = sqlx::query!(
        "UPDATE appointments SET status = ? WHERE id = ?",
        payload.status,
        id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "appointmentUpdated")]).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response(),
    }
}
/// Endpoint POST /api/appointments/:id/complete
/// Marca la cita como completada y crea una consulta médica.
pub async fn complete_appointment(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Response {
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return denied.into_response();
    }

    // 1. Obtener datos de la cita
    let appt = sqlx::query!(
        "SELECT patient_id, reason, status FROM appointments WHERE id = ?",
        id
    )
    .fetch_one(&pool)
    .await;

    let appt = match appt {
        Ok(a) => a,
        Err(_) => return (StatusCode::NOT_FOUND, "Cita no encontrada").into_response(),
    };

    // Evita crear consultas duplicadas al completar dos veces.
    if appt.status != "pending" {
        return (StatusCode::CONFLICT, "La cita ya no está pendiente").into_response();
    }

    // 2. Obtener la organización
    let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await;
    let org_id = org_row.map(|r| r.id).unwrap_or_default();

    // 3. Crear la consulta médica
    let consult_result = crate::consultations::repository::create_consultation(
        &pool,
        &org_id,
        &appt.patient_id,
        &user.id,
        &appt.reason,
        None,
        None,
        None,
    )
    .await;

    if consult_result.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Error al crear consulta").into_response();
    }

    // 4. Marcar la cita como completada
    let _ = sqlx::query!(
        "UPDATE appointments SET status = 'completed' WHERE id = ?",
        id
    )
    .execute(&pool)
    .await;

    (StatusCode::OK, [("HX-Trigger", "appointmentCompleted")]).into_response()
}
