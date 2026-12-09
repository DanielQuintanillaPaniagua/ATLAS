use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::patients::repository;

#[derive(Deserialize)]
pub struct NewPatientForm {
    pub name: String,
    pub species_id: String,
    pub breed: String,
    pub sex: String,
}

/// Endpoint GET /api/patients
pub async fn list_patients_html(State(pool): State<SqlitePool>) -> Html<String> {
    let patients = sqlx::query!(
        r#"
        SELECT p.id, p.name, p.species_id, p.breed, p.sex, c.full_name as "owner_name: Option<String>"
        FROM patients p
        LEFT JOIN patient_owners po ON p.id = po.patient_id
        LEFT JOIN clients c ON po.client_id = c.id
        LIMIT 10
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Nombre</th><th>Especie</th><th>Dueño</th><th>Acciones</th></tr></thead><tbody>",
    );

    if patients.is_empty() {
        html.push_str("<tr><td colspan='4' style='text-align:center;'>No hay pacientes registrados.</td></tr>");
    } else {
        for p in patients {
            let species = if p.species_id == "sp_dog" {
                "Perro"
            } else {
                "Gato"
            };

            // CORRECCIÓN: Usamos unwrap_or en lugar de unwrap_or_else para evitar el error de tipo
            let owner = p
                .owner_name
                .unwrap_or_else(|| Some("Sin dueño".to_string()))
                .unwrap_or_else(|| "Sin dueño".to_string());
            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td><td>{}</td><td><strong>{}</strong></td>
                    <td>
                        <button hx-get='/api/patients/{}' hx-target='#modal-content' hx-trigger='click'>
                            Ver
                        </button>
                    </td>
                </tr>"#,
                p.name, species, owner, p.id
            ));
        }
    }
    html.push_str("</tbody></table>");
    Html(html)
}

/// Endpoint POST /api/patients
pub async fn create_patient(
    State(pool): State<SqlitePool>,
    Form(payload): Form<NewPatientForm>,
) -> Response {
    let org_row = sqlx::query!("SELECT id FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await;

    let org_id = match org_row {
        Ok(row) => row.id,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error: No hay organizaciones",
            )
                .into_response();
        }
    };

    let result = repository::create_patient(
        &pool,
        &org_id,
        &payload.name,
        &payload.species_id,
        Some(&payload.breed),
        Some(&payload.sex),
    )
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "patientCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear paciente: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [("HX-Trigger", "patientError")],
                format!("Error: {}", e),
            )
                .into_response()
        }
    }
}

/// Endpoint GET /api/patients/:id
pub async fn get_patient(Path(id): Path<String>, State(pool): State<SqlitePool>) -> Html<String> {
    let patient_id = id;

    let p = sqlx::query!("SELECT * FROM patients WHERE id = ?", patient_id)
        .fetch_one(&pool)
        .await;

    let clients = sqlx::query!("SELECT id, full_name FROM clients")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    match p {
        Ok(patient) => {
            let species_name = if patient.species_id == "sp_dog" {
                "Perro"
            } else {
                "Gato"
            };
            let sexo = if patient.sex.as_deref() == Some("M") {
                "Macho"
            } else {
                "Hembra"
            };

            let mut client_options = String::new();
            for c in clients {
                client_options.push_str(&format!(
                    "<option value='{}'>{}</option>",
                    c.id, c.full_name
                ));
            }

            // CORRECCIÓN: Cambiamos las comillas dobles por simples en todos los atributos HTML
            let html = format!(
                r#"
                <div style="padding: 1rem;">
                    <h2 style="margin-bottom: 1rem; color: #1a233a;">{} - {}</h2>
                    <p><strong>ID:</strong> {}</p>
                    <p><strong>Especie:</strong> {}</p>
                    <p><strong>Raza:</strong> {}</p>
                    <p><strong>Sexo:</strong> {}</p>
                    <p><strong>Peso:</strong> {} kg</p>
                    
                    <hr style="margin: 1rem 0; border: 0; border-top: 1px solid #e2e8f0;">
                    
                    <h3 style="font-size: 1rem; margin-bottom: 0.5rem;">Asignar Dueño</h3>
                    <form hx-post='/api/patients/link' 
                          hx-target='#patient-list' 
                          hx-swap='innerHTML' 
                          hx-on::after-request='document.getElementById("myModal").style.display="none"'>
                        <input type="hidden" name="patient_id" value="{}">
                        <div class='form-group'>
                            <select name='client_id' required>
                                <option value=''>Selecciona un dueño...</option>
                                {}
                            </select>
                        </div>
                        <button type='submit' class='btn-primary' style='padding: 0.5rem;'>Vincular</button>
                    </form>
                </div>
                "#,
                patient.name,
                species_name,
                patient.id,
                species_name,
                patient.breed.unwrap_or_else(|| "-".to_string()),
                sexo,
                patient.weight.unwrap_or(0.0),
                patient.id,
                client_options
            );
            Html(html)
        }
        Err(_) => Html("<p>Paciente no encontrado</p>".to_string()),
    }
}

#[derive(Deserialize)]
pub struct LinkOwnerForm {
    pub patient_id: String,
    pub client_id: String,
}

/// Endpoint POST /api/patients/link
pub async fn link_owner(
    State(pool): State<SqlitePool>,
    Form(payload): Form<LinkOwnerForm>,
) -> Response {
    let result = repository::link_owner(&pool, &payload.patient_id, &payload.client_id).await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "ownerLinked")]).into_response(),
        Err(e) => {
            println!("Error al vincular dueño: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
