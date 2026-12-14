use crate::finance::model::Invoice;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Crea una nueva factura en la base de datos.
pub async fn create_invoice(
    pool: &SqlitePool,
    org_id: &str,
    client_id: &str,
    amount: f64,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        "INSERT INTO invoices (id, organization_id, client_id, amount) VALUES (?, ?, ?, ?)",
        id,
        org_id,
        client_id,
        amount
    )
    .execute(pool)
    .await?;

    Ok(id)
}

/// Lista todas las facturas de una organización.
pub async fn list_invoices(pool: &SqlitePool, org_id: &str) -> Result<Vec<Invoice>, sqlx::Error> {
    sqlx::query_as::<_, Invoice>(
        "SELECT * FROM invoices WHERE organization_id = ? ORDER BY created_at DESC",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await
}
