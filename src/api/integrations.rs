use axum::{
    extract::{Form, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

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

    // 2. Buscar o crear el cliente
    let client_id = match sqlx::query!(
        "SELECT id FROM clients WHERE telegram_chat_id = ?",
        payload.telegram_chat_id
    )
    .fetch_optional(&pool)
    .await
    {
        Ok(Some(row)) => row.id,
        _ => {
            let new_id = uuid::Uuid::new_v4().to_string();
            let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
                .fetch_one(&pool)
                .await
                .unwrap();
            let _ = sqlx::query!(
                "INSERT INTO clients (id, organization_id, full_name, telegram_chat_id) VALUES (?, ?, ?, ?)",
                new_id, org_row.id, payload.client_name, payload.telegram_chat_id
            )
            .execute(&pool)
            .await;
            new_id
        }
    };

    // 3. Buscar o crear el paciente
    let patient_id = match sqlx::query!(
        "SELECT id FROM patients WHERE name = ? AND organization_id = (SELECT id FROM organizations LIMIT 1)",
        payload.patient_name
    )
    .fetch_optional(&pool)
    .await
    {
        Ok(Some(row)) => row.id,
        _ => {
            let new_id = uuid::Uuid::new_v4().to_string();
            let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
                .fetch_one(&pool)
                .await
                .unwrap();
            let species_id = if payload.species.to_lowercase().contains("gato") { "sp_cat" } else { "sp_dog" };
            let _ = sqlx::query!(
                "INSERT INTO patients (id, organization_id, name, species_id) VALUES (?, ?, ?, ?)",
                new_id, org_row.id, payload.patient_name, species_id
            )
            .execute(&pool)
            .await;
            let _ = sqlx::query!(
                "INSERT INTO patient_owners (patient_id, client_id) VALUES (?, ?)",
                new_id, client_id
            )
            .execute(&pool)
            .await;
            new_id
        }
    };

    // 4. Crear la cita
    let appointment_id = uuid::Uuid::new_v4().to_string();
    let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let result = sqlx::query!(
        "INSERT INTO appointments (id, organization_id, patient_id, scheduled_start, reason) VALUES (?, ?, ?, ?, ?)",
        appointment_id, org_row.id, patient_id, payload.scheduled_start, payload.reason
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => (StatusCode::OK, format!("Cita creada: {}", appointment_id)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response(),
    }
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

    // Contar citas a esa misma hora
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments WHERE scheduled_start = ? AND status != 'cancelled'",
    )
    .bind(&query.scheduled_start)
    .fetch_one(&pool)
    .await
    .unwrap_or(0);

    if count == 0 {
        (StatusCode::OK, "Disponible").into_response()
    } else {
        (StatusCode::OK, "Ocupado").into_response()
    }
}
