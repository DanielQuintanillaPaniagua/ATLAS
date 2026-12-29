//! Listar, editar, archivar y restaurar dueños y productos.

use axum::{
    extract::{Extension, Form, Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::{Sqlite, SqlitePool, Transaction};

use crate::api::auth_middleware::require_role;
use crate::api::error::AppError;
use crate::api::html::escape;
use crate::api::listing::{ListParams, paginate};
use crate::api::validation::{money, quantity, required};
use crate::identity::model::User;

/// Lo que se puede archivar. Los nombres de tabla salen de aquí, nunca del usuario.
#[derive(Clone, Copy)]
pub enum Entity {
    Client,
    Product,
}

impl Entity {
    fn table(self) -> &'static str {
        match self {
            Entity::Client => "clients",
            Entity::Product => "products",
        }
    }

    fn url(self) -> &'static str {
        match self {
            Entity::Client => "/api/clients",
            Entity::Product => "/api/inventory",
        }
    }

    /// Columna con el nombre visible.
    fn label(self) -> &'static str {
        match self {
            Entity::Client => "full_name",
            Entity::Product => "name",
        }
    }

    /// Valores que se guardan en la auditoría.
    fn snapshot(self) -> &'static str {
        match self {
            Entity::Client => {
                "json_object('full_name', full_name, 'phone', phone, 'email', email, 'archived_at', archived_at)"
            }
            Entity::Product => {
                "json_object('name', name, 'category', category, 'price', price, 'stock', stock, 'min_stock', min_stock, 'archived_at', archived_at)"
            }
        }
    }
}

const CLOSE_MODAL: &str = "hx-on::after-request=\"if (event.detail.successful) document.getElementById('myModal').style.display='none'\"";

async fn audit(
    tx: &mut Transaction<'_, Sqlite>,
    user: &User,
    action: &str,
    entity: Entity,
    id: &str,
) -> Result<(), AppError> {
    let sql = format!(
        "INSERT INTO audit_log (user_id, action, entity, entity_id, old_value)
         SELECT ?, ?, '{0}', id, {1} FROM {0} WHERE id = ?",
        entity.table(),
        entity.snapshot()
    );
    let result = sqlx::query(&sql)
        .bind(&user.id)
        .bind(action)
        .bind(id)
        .execute(&mut **tx)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Conflict("El registro no existe"));
    }
    Ok(())
}

fn changed() -> Response {
    (StatusCode::OK, [("HX-Trigger", "recordChanged")]).into_response()
}

/// Botones de cada fila. Archivar solo se muestra al admin.
fn buttons(entity: Entity, id: &str, user: &User) -> String {
    let url = entity.url();
    let mut html =
        format!("<button hx-get='{url}/{id}/edit' hx-target='#modal-content'>Editar</button>");
    if user.role == "admin" {
        html.push_str(&format!(
            " <button hx-post='{url}/{id}/archive' hx-swap='none' hx-confirm='¿Archivar este registro?'>Archivar</button>"
        ));
    }
    html
}

/// Endpoint GET /api/clients
pub async fn list_clients(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Query(params): Query<ListParams>,
) -> Result<Html<String>, AppError> {
    let mut rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, full_name, phone, email FROM clients
         WHERE archived_at IS NULL AND (instr(lower(full_name), lower(?1)) > 0 OR ?1 = '')
         ORDER BY full_name LIMIT ?2 OFFSET ?3",
    )
    .bind(params.q.trim())
    .bind(params.limit())
    .bind(params.offset())
    .fetch_all(&pool)
    .await?;

    let pager = paginate(&mut rows, &params, "/api/clients", "client-list");
    let mut html = String::from(
        "<table class='client-table'><thead><tr><th>Nombre</th><th>Teléfono</th><th>Email</th><th>Acciones</th></tr></thead><tbody>",
    );
    for (id, name, phone, email) in rows {
        html.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>
                <button hx-get='/api/clients/{id}' hx-target='#modal-content'>Ver</button> {}
            </td></tr>",
            escape(&name),
            escape(phone.as_deref().unwrap_or("-")),
            escape(email.as_deref().unwrap_or("-")),
            buttons(Entity::Client, &id, &user),
        ));
    }
    html.push_str("</tbody></table>");
    html.push_str(&pager);
    Ok(Html(html))
}

/// Endpoint GET /api/inventory
pub async fn list_products(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Query(params): Query<ListParams>,
) -> Result<Html<String>, AppError> {
    let mut rows: Vec<(String, String, String, f64, i64, i64)> = sqlx::query_as(
        "SELECT id, name, category, price, stock, min_stock FROM products
         WHERE archived_at IS NULL AND (instr(lower(name), lower(?1)) > 0 OR ?1 = '')
         ORDER BY name LIMIT ?2 OFFSET ?3",
    )
    .bind(params.q.trim())
    .bind(params.limit())
    .bind(params.offset())
    .fetch_all(&pool)
    .await?;

    let pager = paginate(&mut rows, &params, "/api/inventory", "inventory-list");
    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Producto</th><th>Categoría</th><th>Precio</th><th>Stock</th><th>Estado</th><th>Acciones</th></tr></thead><tbody>",
    );
    for (id, name, category, price, stock, min_stock) in rows {
        let (class, text) = if stock <= min_stock {
            ("status-pending", "Stock Bajo")
        } else {
            ("status-completed", "Disponible")
        };
        html.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td>${price:.2}</td><td>{stock} und.</td>
             <td><span class='{class}'>{text}</span></td><td>{}</td></tr>",
            escape(&name),
            escape(&category),
            buttons(Entity::Product, &id, &user),
        ));
    }
    html.push_str("</tbody></table>");
    html.push_str(&pager);
    Ok(Html(html))
}

/// Endpoint GET /api/clients/:id/edit
pub async fn edit_client_form(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, AppError> {
    let (name, phone, email): (String, Option<String>, Option<String>) =
        sqlx::query_as("SELECT full_name, phone, email FROM clients WHERE id = ?")
            .bind(&id)
            .fetch_one(&pool)
            .await?;

    Ok(Html(format!(
        "<h2>Editar dueño</h2>
        <form hx-post='/api/clients/{id}/edit' hx-swap='none' {CLOSE_MODAL}>
            <div class='form-group'><label>Nombre</label>
                <input type='text' name='full_name' value='{}' required></div>
            <div class='form-group'><label>Teléfono</label>
                <input type='text' name='phone' value='{}'></div>
            <div class='form-group'><label>Email</label>
                <input type='email' name='email' value='{}'></div>
            <button type='submit' class='btn-primary'>Guardar cambios</button>
        </form>",
        escape(&name),
        escape(phone.as_deref().unwrap_or("")),
        escape(email.as_deref().unwrap_or("")),
    )))
}

#[derive(Deserialize)]
pub struct EditClientForm {
    full_name: String,
    phone: String,
    email: String,
}

/// Endpoint POST /api/clients/:id/edit
pub async fn update_client(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Form(form): Form<EditClientForm>,
) -> Result<Response, AppError> {
    let name = required(&form.full_name)?;

    let mut tx = pool.begin().await?;
    audit(&mut tx, &user, "edit", Entity::Client, &id).await?;
    sqlx::query(
        "UPDATE clients SET full_name = ?, phone = ?, email = ?, updated_at = datetime('now')
         WHERE id = ?",
    )
    .bind(name)
    .bind(form.phone.trim())
    .bind(form.email.trim())
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(changed())
}

/// Endpoint GET /api/inventory/:id/edit
pub async fn edit_product_form(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, AppError> {
    let (name, category, price, stock, min_stock): (String, String, f64, i64, i64) =
        sqlx::query_as("SELECT name, category, price, stock, min_stock FROM products WHERE id = ?")
            .bind(&id)
            .fetch_one(&pool)
            .await?;

    let options: String = ["Medicamento", "Vacuna", "Alimento", "Insumo"]
        .iter()
        .map(|option| {
            let selected = if *option == category { "selected" } else { "" };
            format!("<option {selected}>{option}</option>")
        })
        .collect();

    Ok(Html(format!(
        "<h2>Editar producto</h2>
        <form hx-post='/api/inventory/{id}/edit' hx-swap='none' {CLOSE_MODAL}>
            <div class='form-group'><label>Nombre</label>
                <input type='text' name='name' value='{}' required></div>
            <div class='form-group'><label>Categoría</label>
                <select name='category'>{options}</select></div>
            <div class='form-group'><label>Precio ($)</label>
                <input type='number' step='0.01' min='0' name='price' value='{price}' required></div>
            <div class='form-group'><label>Stock</label>
                <input type='number' min='0' name='stock' value='{stock}' required></div>
            <div class='form-group'><label>Stock mínimo</label>
                <input type='number' min='0' name='min_stock' value='{min_stock}' required></div>
            <button type='submit' class='btn-primary'>Guardar cambios</button>
        </form>",
        escape(&name),
    )))
}

#[derive(Deserialize)]
pub struct EditProductForm {
    name: String,
    category: String,
    price: String,
    stock: String,
    min_stock: String,
}

/// Endpoint POST /api/inventory/:id/edit
pub async fn update_product(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Form(form): Form<EditProductForm>,
) -> Result<Response, AppError> {
    // Cambiar precios y existencias no le corresponde a recepción.
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return Ok(denied.into_response());
    }
    let name = required(&form.name)?;
    let category = required(&form.category)?;
    let price = money(&form.price)?;
    let stock = quantity(&form.stock)?;
    let min_stock = quantity(&form.min_stock)?;

    let mut tx = pool.begin().await?;
    audit(&mut tx, &user, "edit", Entity::Product, &id).await?;
    sqlx::query(
        "UPDATE products SET name = ?, category = ?, price = ?, stock = ?, min_stock = ?,
         updated_at = datetime('now') WHERE id = ?",
    )
    .bind(name)
    .bind(category)
    .bind(price)
    .bind(stock)
    .bind(min_stock)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(changed())
}

async fn set_archived(
    pool: &SqlitePool,
    user: &User,
    entity: Entity,
    id: &str,
    archived: bool,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(user, &["admin"]) {
        return Ok(denied.into_response());
    }
    let (action, value, condition) = if archived {
        ("archive", "datetime('now')", "IS NULL")
    } else {
        ("restore", "NULL", "IS NOT NULL")
    };
    let sql = format!(
        "UPDATE {} SET archived_at = {value} WHERE id = ? AND archived_at {condition}",
        entity.table()
    );

    let mut tx = pool.begin().await?;
    audit(&mut tx, user, action, entity, id).await?;
    let result = sqlx::query(&sql).bind(id).execute(&mut *tx).await?;
    if result.rows_affected() == 0 {
        return Err(AppError::Conflict("El registro ya estaba así"));
    }
    tx.commit().await?;

    Ok(changed())
}

async fn archived_list(
    pool: &SqlitePool,
    user: &User,
    entity: Entity,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(user, &["admin"]) {
        return Ok(denied.into_response());
    }
    let sql = format!(
        "SELECT id, {}, archived_at FROM {} WHERE archived_at IS NOT NULL ORDER BY archived_at DESC",
        entity.label(),
        entity.table()
    );
    let rows: Vec<(String, String, String)> = sqlx::query_as(&sql).fetch_all(pool).await?;

    let mut html = String::from("<h2>Archivados</h2>");
    if rows.is_empty() {
        html.push_str("<p>No hay registros archivados.</p>");
    }
    for (id, name, date) in rows {
        html.push_str(&format!(
            "<p>{} ({date}) <button hx-post='{}/{id}/restore' hx-swap='none' {CLOSE_MODAL}>Restaurar</button></p>",
            escape(&name),
            entity.url(),
        ));
    }
    Ok(Html(html).into_response())
}

// Un handler corto por ruta; la lógica común está arriba.
macro_rules! archive_handlers {
    ($entity:expr, $archive:ident, $restore:ident, $archived:ident) => {
        pub async fn $archive(
            Path(id): Path<String>,
            State(pool): State<SqlitePool>,
            Extension(user): Extension<User>,
        ) -> Result<Response, AppError> {
            set_archived(&pool, &user, $entity, &id, true).await
        }

        pub async fn $restore(
            Path(id): Path<String>,
            State(pool): State<SqlitePool>,
            Extension(user): Extension<User>,
        ) -> Result<Response, AppError> {
            set_archived(&pool, &user, $entity, &id, false).await
        }

        pub async fn $archived(
            State(pool): State<SqlitePool>,
            Extension(user): Extension<User>,
        ) -> Result<Response, AppError> {
            archived_list(&pool, &user, $entity).await
        }
    };
}

archive_handlers!(
    Entity::Client,
    archive_client,
    restore_client,
    archived_clients
);
archive_handlers!(
    Entity::Product,
    archive_product,
    restore_product,
    archived_products
);
