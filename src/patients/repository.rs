use crate::patients::model::Patient;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Obtiene todos los pacientes de una organización.
pub async fn list_patients(
    pool: &SqlitePool,
    organization_id: &str,
) -> Result<Vec<Patient>, sqlx::Error> {
    sqlx::query_as::<_, Patient>(
        "SELECT * FROM patients WHERE organization_id = ? ORDER BY created_at DESC",
    )
    .bind(organization_id)
    .fetch_all(pool)
    .await
}

/// Crea un nuevo paciente.
pub async fn create_patient(
    pool: &SqlitePool,
    organization_id: &str,
    name: &str,
    species_id: &str,
    breed: Option<&str>,
    sex: Option<&str>,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        r#"
        INSERT INTO patients (id, organization_id, name, species_id, breed, sex)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        id,
        organization_id,
        name,
        species_id,
        breed,
        sex
    )
    .execute(pool)
    .await?;

    Ok(id)
}
pub async fn link_owner(
    pool: &SqlitePool,
    patient_id: &str,
    client_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO patient_owners (patient_id, client_id) VALUES (?, ?)",
        patient_id,
        client_id
    )
    .execute(pool)
    .await?;
    Ok(())
}
