//! Listar, editar, archivar y restaurar pacientes, con auditoría.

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
use crate::api::validation::required;
use crate::identity::model::User;

/// Guarda cómo estaba el paciente ANTES del cambio.
async fn audit(
    tx: &mut Transaction<'_, Sqlite>,
    user: &User,
    action: &str,
    patient_id: &str,
) -> Result<(), AppError> {
    let result = sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity, entity_id, old_value)
         SELECT ?, ?, 'patient', id,
                json_object('name', name, 'species_id', species_id, 'breed', breed,
                            'sex', sex, 'weight', weight, 'archived_at', archived_at)
         FROM patients WHERE id = ?",
    )
    .bind(&user.id)
    .bind(action)
    .bind(patient_id)
    .execute(&mut **tx)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Conflict("El paciente no existe"));
    }
    Ok(())
}

fn changed() -> Response {
    (StatusCode::OK, [("HX-Trigger", "patientChanged")]).into_response()
}

/// Endpoint GET /api/patients
pub async fn list(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Query(params): Query<ListParams>,
) -> Result<Html<String>, AppError> {
    let mut patients: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT p.id, p.name, p.species_id, c.full_name
         FROM patients p
         LEFT JOIN patient_owners po ON p.id = po.patient_id
         LEFT JOIN clients c ON po.client_id = c.id
         WHERE p.archived_at IS NULL
           AND (instr(lower(p.name), lower(?1)) > 0
                OR instr(lower(IFNULL(c.full_name, '')), lower(?1)) > 0 OR ?1 = '')
         ORDER BY p.created_at DESC
         LIMIT ?2 OFFSET ?3",
    )
    .bind(params.q.trim())
    .bind(params.limit())
    .bind(params.offset())
    .fetch_all(&pool)
    .await?;

    let pager = paginate(&mut patients, &params, "/api/patients", "patient-list");
    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Nombre</th><th>Especie</th><th>Dueño</th><th>Acciones</th></tr></thead><tbody>",
    );
    if patients.is_empty() {
        html.push_str("<tr><td colspan='4'>No se encontraron pacientes.</td></tr>");
    }
    for (id, name, species_id, owner) in patients {
        let species = if species_id == "sp_dog" {
            "Perro"
        } else {
            "Gato"
        };
        // El botón solo se muestra al admin; el servidor también lo comprueba.
        let archive_button = if user.role == "admin" {
            format!(
                "<button hx-post='/api/patients/{id}/archive' hx-swap='none' hx-confirm='¿Archivar este paciente?'>Archivar</button>"
            )
        } else {
            String::new()
        };
        html.push_str(&format!(
            "<tr><td>{}</td><td>{species}</td><td><strong>{}</strong></td><td>
                <button hx-get='/api/patients/{id}' hx-target='#modal-content'>Ver</button>
                <button hx-get='/api/patients/{id}/edit' hx-target='#modal-content'>Editar</button>
                {archive_button}
            </td></tr>",
            escape(&name),
            escape(owner.as_deref().unwrap_or("Sin dueño")),
        ));
    }
    html.push_str("</tbody></table>");
    html.push_str(&pager);
    Ok(Html(html))
}

/// Endpoint GET /api/patients/:id/edit
pub async fn edit_form(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, AppError> {
    let (name, species_id, breed, sex, weight): (
        String,
        String,
        Option<String>,
        Option<String>,
        Option<f64>,
    ) = sqlx::query_as("SELECT name, species_id, breed, sex, weight FROM patients WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await?;

    let selected = |yes: bool| if yes { "selected" } else { "" };

    Ok(Html(format!(
        "<h2>Editar paciente</h2>
        <form hx-post='/api/patients/{id}/edit' hx-swap='none'
              hx-on::after-request=\"if (event.detail.successful) document.getElementById('myModal').style.display='none'\">
            <div class='form-group'><label>Nombre</label>
                <input type='text' name='name' value='{name}' required></div>
            <div class='form-group'><label>Especie</label>
                <select name='species_id'>
                    <option value='sp_dog' {dog}>Perro</option>
                    <option value='sp_cat' {cat}>Gato</option>
                </select></div>
            <div class='form-group'><label>Raza</label>
                <input type='text' name='breed' value='{breed}'></div>
            <div class='form-group'><label>Sexo</label>
                <select name='sex'>
                    <option value=''>Sin especificar</option>
                    <option value='M' {male}>Macho</option>
                    <option value='H' {female}>Hembra</option>
                </select></div>
            <div class='form-group'><label>Peso (kg)</label>
                <input type='number' step='0.1' min='0' name='weight' value='{weight}'></div>
            <button type='submit' class='btn-primary'>Guardar cambios</button>
        </form>",
        name = escape(&name),
        breed = escape(breed.as_deref().unwrap_or("")),
        weight = weight.map(|w| w.to_string()).unwrap_or_default(),
        dog = selected(species_id == "sp_dog"),
        cat = selected(species_id == "sp_cat"),
        male = selected(sex.as_deref() == Some("M")),
        female = selected(sex.as_deref() == Some("H")),
    )))
}

#[derive(Deserialize)]
pub struct EditPatientForm {
    name: String,
    species_id: String,
    breed: String,
    sex: String,
    weight: String,
}

/// Endpoint POST /api/patients/:id/edit
pub async fn update(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
    Form(form): Form<EditPatientForm>,
) -> Result<Response, AppError> {
    let name = required(&form.name)?;
    if !["sp_dog", "sp_cat"].contains(&form.species_id.as_str()) {
        return Err(AppError::Validation("La especie no es válida"));
    }
    let sex = match form.sex.as_str() {
        "" => None,
        "M" | "H" => Some(form.sex.as_str()),
        _ => return Err(AppError::Validation("El sexo no es válido")),
    };
    let weight = match form.weight.trim() {
        "" => None,
        text => match text.parse::<f64>() {
            Ok(w) if w.is_finite() && w > 0.0 => Some(w),
            _ => return Err(AppError::Validation("El peso no es válido")),
        },
    };

    // El registro de auditoría y el cambio se guardan juntos o no se guarda nada.
    let mut tx = pool.begin().await?;
    audit(&mut tx, &user, "edit", &id).await?;
    sqlx::query(
        "UPDATE patients SET name = ?, species_id = ?, breed = ?, sex = ?, weight = ?,
         updated_at = datetime('now') WHERE id = ?",
    )
    .bind(name)
    .bind(&form.species_id)
    .bind(form.breed.trim())
    .bind(sex)
    .bind(weight)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(changed())
}

/// Endpoint POST /api/patients/:id/archive
pub async fn archive(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Result<Response, AppError> {
    set_archived(&pool, &user, &id, true).await
}

/// Endpoint POST /api/patients/:id/restore
pub async fn restore(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Result<Response, AppError> {
    set_archived(&pool, &user, &id, false).await
}

async fn set_archived(
    pool: &SqlitePool,
    user: &User,
    id: &str,
    archived: bool,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(user, &["admin"]) {
        return Ok(denied.into_response());
    }
    let (action, sql) = if archived {
        (
            "archive",
            "UPDATE patients SET archived_at = datetime('now') WHERE id = ? AND archived_at IS NULL",
        )
    } else {
        (
            "restore",
            "UPDATE patients SET archived_at = NULL WHERE id = ? AND archived_at IS NOT NULL",
        )
    };

    let mut tx = pool.begin().await?;
    audit(&mut tx, user, action, id).await?;
    let result = sqlx::query(sql).bind(id).execute(&mut *tx).await?;
    // Si no cambió nada, al salir sin `commit` se descarta también la auditoría.
    if result.rows_affected() == 0 {
        return Err(AppError::Conflict("El paciente ya estaba así"));
    }
    tx.commit().await?;

    Ok(changed())
}

/// Endpoint GET /api/patients/archived
pub async fn list_archived(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Result<Response, AppError> {
    if let Err(denied) = require_role(&user, &["admin"]) {
        return Ok(denied.into_response());
    }
    let patients: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, name, archived_at FROM patients
         WHERE archived_at IS NOT NULL ORDER BY archived_at DESC",
    )
    .fetch_all(&pool)
    .await?;

    let mut html = String::from("<h2>Pacientes archivados</h2>");
    if patients.is_empty() {
        html.push_str("<p>No hay pacientes archivados.</p>");
    }
    for (id, name, date) in patients {
        html.push_str(&format!(
            "<p>{} ({date}) <button hx-post='/api/patients/{id}/restore' hx-swap='none'
                hx-on::after-request=\"document.getElementById('myModal').style.display='none'\">Restaurar</button></p>",
            escape(&name),
        ));
    }
    Ok(Html(html).into_response())
}
