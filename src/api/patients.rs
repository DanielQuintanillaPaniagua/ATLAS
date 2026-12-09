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
/// Devuelve el HTML de la tabla con los pacientes.
pub async fn list_patients_html(State(pool): State<SqlitePool>) -> Html<String> {
    let patients = sqlx::query!("SELECT id, name, species_id, breed, sex FROM patients LIMIT 10")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Nombre</th><th>Especie</th><th>Raza</th><th>Sexo</th><th>Acciones</th></tr></thead><tbody>",
    );

    if patients.is_empty() {
        html.push_str("<tr><td colspan='5' style='text-align:center;'>No hay pacientes registrados.</td></tr>");
    } else {
        for p in patients {
            let species = if p.species_id == "sp_dog" {
                "Perro"
            } else {
                "Gato"
            };
            let breed = p.breed.unwrap_or_else(|| "-".to_string());
            let sexo = if p.sex == Some("M".to_string()) {
                "Macho"
            } else {
                "Hembra"
            };

            // CORRECCIÓN: Usamos comillas simples en los atributos HTML
            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td><td>{}</td><td>{}</td><td>{}</td>
                    <td>
                        <button hx-get='/api/patients/{}' hx-target='#modal-content' hx-trigger='click'>
                            Ver
                        </button>
                    </td>
                </tr>"#,
                p.name, species, breed, sexo, p.id
            ));
        }
    }
    html.push_str("</tbody></table>");
    Html(html)
}

/// Endpoint POST /api/patients
/// Crea un nuevo paciente y notifica a HTMX.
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

    match p {
        Ok(patient) => {
            // --- AQUÍ VAN LAS DOS LÍNEAS NUEVAS ---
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
            // --------------------------------------

            let html = format!(
                r#"
                <div style="padding: 1rem;">
                    <h2 style="margin-bottom: 1rem; color: #1a233a;">{} - {}</h2>
                    <p><strong>ID:</strong> {}</p>
                    <p><strong>Especie:</strong> {}</p>
                    <p><strong>Raza:</strong> {}</p>
                    <p><strong>Sexo:</strong> {}</p>
                    <p><strong>Peso:</strong> {} kg</p>
                </div>
                "#,
                patient.name,
                species_name,
                patient.id,
                species_name,
                patient.breed.unwrap_or_else(|| "-".to_string()),
                sexo,
                patient.weight.unwrap_or(0.0)
            );
            Html(html)
        }
        Err(_) => Html("<p>Paciente no encontrado</p>".to_string()),
    }
}
