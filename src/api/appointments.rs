//! Agenda: listar, crear, reprogramar, cancelar y completar citas.

use axum::{
    extract::{Extension, Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::auth_middleware::require_role;
use crate::api::error::AppError;
use crate::api::html::escape;
use crate::api::validation::{date_time, required};
use crate::appointments::repository;
use crate::identity::model::User;

const NOT_PENDING: AppError = AppError::Conflict("La cita ya no está pendiente");

#[derive(Deserialize)]
pub struct NewAppointmentForm {
    pub patient_id: String,
    pub scheduled_start: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct RescheduleForm {
    pub scheduled_start: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct UpdateStatusForm {
    pub status: String,
}

fn done(event: &'static str) -> Response {
    (StatusCode::OK, [("HX-Trigger", event)]).into_response()
}

/// Endpoint GET /api/appointments
pub async fn list_appointments_html(
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, AppError> {
    // Primero las pendientes, por fecha.
    let appointments: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT a.id, a.scheduled_start, a.reason, a.status, p.name
         FROM appointments a
         JOIN patients p ON a.patient_id = p.id
         ORDER BY a.status != 'pending', a.scheduled_start
         LIMIT 100",
    )
    .fetch_all(&pool)
    .await?;

    let mut html = String::from(
        "<table class='appointment-table'><thead><tr><th>Hora</th><th>Paciente</th><th>Motivo</th><th>Estado</th><th>Acciones</th></tr></thead><tbody>",
    );
    if appointments.is_empty() {
        html.push_str("<tr><td colspan='5'>No hay citas agendadas.</td></tr>");
    }
    for (id, start, reason, status, patient) in appointments {
        let (class, text) = match status.as_str() {
            "pending" => ("status-pending", "Pendiente"),
            "cancelled" => ("status-pending", "Cancelada"),
            _ => ("status-completed", "Completada"),
        };
        let actions = if status == "pending" {
            format!(
                "<button hx-post='/api/appointments/{id}/complete' hx-swap='none'>Completar</button>
                 <button hx-get='/api/appointments/{id}/edit' hx-target='#modal-content'>Reprogramar</button>
                 <button hx-post='/api/appointments/{id}/status' hx-vals='{{\"status\":\"cancelled\"}}' hx-swap='none' hx-confirm='¿Cancelar esta cita?'>Cancelar</button>"
            )
        } else {
            String::new()
        };
        html.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td>
             <td><span class='{class}'>{text}</span></td><td>{actions}</td></tr>",
            escape(&start),
            escape(&patient),
            escape(&reason),
        ));
    }
    html.push_str("</tbody></table>");

    // Opciones del formulario, enviadas fuera de la tabla (HTMX out-of-band).
    let patients: Vec<(String, String)> =
        sqlx::query_as("SELECT id, name FROM patients WHERE archived_at IS NULL ORDER BY name")
            .fetch_all(&pool)
            .await?;
    let options: String = patients
        .iter()
        .map(|(id, name)| format!("<option value='{id}'>{}</option>", escape(name)))
        .collect();
    html.push_str(&format!(
        "<div id='patient-options' hx-swap-oob='innerHTML'>{options}</div>"
    ));

    Ok(Html(html))
}

/// Endpoint POST /api/appointments
pub async fn create_appointment(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewAppointmentForm>,
) -> Result<Response, AppError> {
    let start = date_time(&payload.scheduled_start)?;
    let reason = required(&payload.reason)?;
    let org_id: String = sqlx::query_scalar("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await?;

    repository::create_appointment(&pool, &org_id, &payload.patient_id, &start, reason).await?;

    Ok(done("appointmentCreated"))
}

/// Endpoint GET /api/appointments/:id/edit
pub async fn reschedule_form(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, AppError> {
    let (start, reason): (String, String) =
        sqlx::query_as("SELECT scheduled_start, reason FROM appointments WHERE id = ?")
            .bind(&id)
            .fetch_one(&pool)
            .await?;

    Ok(Html(format!(
        "<h2>Reprogramar cita</h2>
        <form hx-post='/api/appointments/{id}/edit' hx-swap='none'
              hx-on::after-request=\"if (event.detail.successful) document.getElementById('myModal').style.display='none'\">
            <div class='form-group'><label>Fecha y hora</label>
                <input type='datetime-local' name='scheduled_start' value='{}' required></div>
            <div class='form-group'><label>Motivo</label>
                <input type='text' name='reason' value='{}' required></div>
            <button type='submit' class='btn-primary'>Guardar cambios</button>
        </form>",
        escape(&start),
        escape(&reason),
    )))
}

/// Endpoint POST /api/appointments/:id/edit
pub async fn reschedule(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Form(payload): Form<RescheduleForm>,
) -> Result<Response, AppError> {
    let start = date_time(&payload.scheduled_start)?;
    let reason = required(&payload.reason)?;

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity, entity_id, old_value)
         SELECT ?, 'edit', 'appointment', id,
                json_object('scheduled_start', scheduled_start, 'reason', reason)
         FROM appointments WHERE id = ?",
    )
    .bind(&user.id)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    let result = sqlx::query(
        "UPDATE appointments SET scheduled_start = ?, reason = ?, updated_at = datetime('now')
         WHERE id = ? AND status = 'pending'",
    )
    .bind(&start)
    .bind(reason)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(NOT_PENDING);
    }
    tx.commit().await?;

    Ok(done("appointmentChanged"))
}

/// Endpoint POST /api/appointments/:id/status (solo permite cancelar)
pub async fn update_appointment_status(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Form(payload): Form<UpdateStatusForm>,
) -> Result<Response, AppError> {
    if payload.status != "cancelled" {
        return Err(AppError::Validation("Estado no válido"));
    }
    let result = sqlx::query(
        "UPDATE appointments SET status = 'cancelled' WHERE id = ? AND status = 'pending'",
    )
    .bind(&id)
    .execute(&pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(NOT_PENDING);
    }
    Ok(done("appointmentChanged"))
}

/// Endpoint POST /api/appointments/:id/complete
/// Marca la cita como completada y crea la consulta, todo o nada.
pub async fn complete_appointment(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return Ok(denied.into_response());
    }

    let mut tx = pool.begin().await?;
    let result = sqlx::query(
        "UPDATE appointments SET status = 'completed' WHERE id = ? AND status = 'pending'",
    )
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(NOT_PENDING);
    }
    sqlx::query(
        "INSERT INTO consultations (id, organization_id, patient_id, veterinarian_id, reason)
         SELECT ?, organization_id, patient_id, ?, reason FROM appointments WHERE id = ?",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&user.id)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(done("appointmentChanged"))
}
