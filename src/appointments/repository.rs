use crate::appointments::model::Appointment;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Lista las citas de una organización, ordenadas por fecha de inicio.
pub async fn list_appointments(
    pool: &SqlitePool,
    org_id: &str,
) -> Result<Vec<Appointment>, sqlx::Error> {
    sqlx::query_as::<_, Appointment>(
        "SELECT * FROM appointments WHERE organization_id = ? ORDER BY scheduled_start ASC",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await
}

/// Crea una nueva cita médica.
pub async fn create_appointment(
    pool: &SqlitePool,
    org_id: &str,
    patient_id: &str,
    scheduled_start: &str,
    reason: &str,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        "INSERT INTO appointments (id, organization_id, patient_id, scheduled_start, reason) VALUES (?, ?, ?, ?, ?)",
        id, org_id, patient_id, scheduled_start, reason
    )
    .execute(pool)
    .await?;

    Ok(id)
}
