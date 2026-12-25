use crate::inventory::model::Product;
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn list_products(pool: &SqlitePool, org_id: &str) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE organization_id = ? ORDER BY name ASC",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)] // TODO: agrupar en un struct
pub async fn create_product(
    pool: &SqlitePool,
    org_id: &str,
    name: &str,
    category: &str,
    price: f64,
    stock: i64,
    min_stock: i64,
    expiration_date: Option<&str>,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        r#"
        INSERT INTO products (id, organization_id, name, category, price, stock, min_stock, expiration_date)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
        id, org_id, name, category, price, stock, min_stock, expiration_date
    )
    .execute(pool)
    .await?;

    Ok(id)
}
