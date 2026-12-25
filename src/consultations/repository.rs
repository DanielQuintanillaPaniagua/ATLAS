use crate::consultations::model::Consultation;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Crea una nueva consulta médica en la base de datos.
#[allow(clippy::too_many_arguments)] // TODO: agrupar en un struct
pub async fn create_consultation(
    pool: &SqlitePool,
    org_id: &str,
    patient_id: &str,
    vet_id: &str,
    reason: &str,
    diagnosis: Option<&str>,
    weight: Option<f64>,
    notes: Option<&str>,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        r#"
        INSERT INTO consultations (id, organization_id, patient_id, veterinarian_id, reason, diagnosis, weight, notes)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
        id,
        org_id,
        patient_id,
        vet_id,
        reason,
        diagnosis,
        weight,
        notes
    )
    .execute(pool)
    .await?;

    Ok(id)
}

/// Lista las consultas de un paciente en específico.
pub async fn list_consultations_by_patient(
    pool: &SqlitePool,
    patient_id: &str,
) -> Result<Vec<Consultation>, sqlx::Error> {
    sqlx::query_as::<_, Consultation>(
        "SELECT * FROM consultations WHERE patient_id = ? ORDER BY consultation_date DESC",
    )
    .bind(patient_id)
    .fetch_all(pool)
    .await
}
