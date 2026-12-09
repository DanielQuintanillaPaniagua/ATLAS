use crate::clients::model::Client;
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn list_clients(pool: &SqlitePool, org_id: &str) -> Result<Vec<Client>, sqlx::Error> {
    sqlx::query_as::<_, Client>(
        "SELECT * FROM clients WHERE organization_id = ? ORDER BY full_name",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await
}

pub async fn create_client(
    pool: &SqlitePool,
    org_id: &str,
    full_name: &str,
    phone: Option<&str>,
    email: Option<&str>,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    sqlx::query!(
        "INSERT INTO clients (id, organization_id, full_name, phone, email) VALUES (?, ?, ?, ?, ?)",
        id,
        org_id,
        full_name,
        phone,
        email
    )
    .execute(pool)
    .await?;
    Ok(id)
}
