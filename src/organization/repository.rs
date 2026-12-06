use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn create_tenant_with_admin(
    pool: &SqlitePool,
    org_name: &str,
    branch_name: &str,
    admin_user_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut tx = pool.begin().await?;

    let org_id = Uuid::new_v4().to_string();
    sqlx::query!(
        "INSERT INTO organizations (id, name) VALUES (?, ?)",
        org_id,
        org_name
    )
    .execute(&mut *tx)
    .await?;

    let branch_id = Uuid::new_v4().to_string();
    sqlx::query!(
        "INSERT INTO branches (id, organization_id, name, branch_code) VALUES (?, ?, ?, ?)",
        branch_id,
        org_id,
        branch_name,
        "MAIN"
    )
    .execute(&mut *tx)
    .await?;

    let role_id = Uuid::new_v4().to_string();
    sqlx::query!(
        "INSERT INTO roles (id, organization_id, name, description) VALUES (?, ?, ?, ?)",
        role_id,
        org_id,
        "Admin",
        "Administrador total de la organización"
    )
    .execute(&mut *tx)
    .await?;

    let member_id = Uuid::new_v4().to_string();
    sqlx::query!(
        "INSERT INTO organization_members (id, organization_id, user_id) VALUES (?, ?, ?)",
        member_id,
        org_id,
        admin_user_id
    )
    .execute(&mut *tx)
    .await?;

    sqlx::query!(
        "INSERT INTO member_roles (member_id, role_id) VALUES (?, ?)",
        member_id,
        role_id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(())
}
