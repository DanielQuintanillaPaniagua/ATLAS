use axum::{
    extract::{Form, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::error::AppError;
use crate::api::validation::{date_time, required};

#[derive(Deserialize)]
pub struct NewAppointmentFromBot {
    pub telegram_chat_id: String,
    pub client_name: String,
    pub patient_name: String,
    pub species: String,
    pub reason: String,
    pub scheduled_start: String,
}

/// Endpoint POST /api/integrations/appointment
/// Recibe datos desde n8n (Telegram + IA) y crea la cita.
pub async fn create_appointment_from_bot(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Form(payload): Form<NewAppointmentFromBot>,
) -> Response {
    // 1. Verificar API Key desde la configuración
    let cfg = match crate::config::load() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Error de config").into_response(),
    };

    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if api_key != cfg.integrations.api_key {
        return (StatusCode::UNAUTHORIZED, "API Key inválida").into_response();
    }

    match book_appointment(&pool, &payload).await {
        Ok(id) => (StatusCode::OK, format!("Cita creada: {id}")).into_response(),
        Err(error) => error.into_response(),
    }
}

/// Crea (si hace falta) el dueño y la mascota, y agenda la cita.
/// Todo va en una transacción: si un paso falla, no se guarda nada.
async fn book_appointment(
    pool: &SqlitePool,
    payload: &NewAppointmentFromBot,
) -> Result<String, AppError> {
    let chat_id = required(&payload.telegram_chat_id)?;
    let client_name = required(&payload.client_name)?;
    let patient_name = required(&payload.patient_name)?;
    let reason = required(&payload.reason)?;
    let start = date_time(&payload.scheduled_start)?;

    let mut tx = pool.begin().await?;

    let org_id: String = sqlx::query_scalar("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&mut *tx)
        .await?;

    let found: Option<String> =
        sqlx::query_scalar("SELECT id FROM clients WHERE telegram_chat_id = ?")
            .bind(chat_id)
            .fetch_optional(&mut *tx)
            .await?;
    let client_id = match found {
        Some(id) => id,
        None => {
            let id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO clients (id, organization_id, full_name, telegram_chat_id) VALUES (?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&org_id)
            .bind(client_name)
            .bind(chat_id)
            .execute(&mut *tx)
            .await?;
            id
        }
    };

    // La mascota se busca por nombre Y dueño: dos "Firulais" no son el mismo.
    let found: Option<String> = sqlx::query_scalar(
        "SELECT p.id FROM patients p
         JOIN patient_owners po ON po.patient_id = p.id
         WHERE po.client_id = ? AND p.name = ? COLLATE NOCASE AND p.archived_at IS NULL",
    )
    .bind(&client_id)
    .bind(patient_name)
    .fetch_optional(&mut *tx)
    .await?;
    let patient_id = match found {
        Some(id) => id,
        None => {
            let id = Uuid::new_v4().to_string();
            let species_id = if payload.species.to_lowercase().contains("gato") {
                "sp_cat"
            } else {
                "sp_dog"
            };
            sqlx::query(
                "INSERT INTO patients (id, organization_id, name, species_id) VALUES (?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&org_id)
            .bind(patient_name)
            .bind(species_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("INSERT INTO patient_owners (patient_id, client_id) VALUES (?, ?)")
                .bind(&id)
                .bind(&client_id)
                .execute(&mut *tx)
                .await?;
            id
        }
    };

    let appointment_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO appointments (id, organization_id, patient_id, scheduled_start, reason) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&appointment_id)
    .bind(&org_id)
    .bind(&patient_id)
    .bind(&start)
    .bind(reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(appointment_id)
}

use axum::extract::Query;

#[derive(Deserialize)]
pub struct AvailabilityQuery {
    pub scheduled_start: String,
}

/// Endpoint GET /api/integrations/availability?start=2026-12-26T10:00
/// Devuelve si hay disponibilidad a esa hora.
pub async fn check_availability(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Query(query): Query<AvailabilityQuery>,
) -> Response {
    // Verificar API Key (opcional, pero recomendado)
    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let cfg = match crate::config::load() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Error de config").into_response(),
    };
    if api_key != cfg.integrations.api_key {
        return (StatusCode::UNAUTHORIZED, "API Key inválida").into_response();
    }

    let start = match date_time(&query.scheduled_start) {
        Ok(start) => start,
        Err(error) => return error.into_response(),
    };

    // Contar citas a esa misma hora
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments WHERE scheduled_start = ? AND status != 'cancelled'",
    )
    .bind(&start)
    .fetch_one(&pool)
    .await
    .unwrap_or(1); // ante un error, mejor no ofrecer la hora

    if count == 0 {
        (StatusCode::OK, "Disponible").into_response()
    } else {
        (StatusCode::OK, "Ocupado").into_response()
    }
}
