use crate::api::html::escape;
use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::patients::repository;
use axum::http::header;
use printpdf::*;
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
                escape(&p.name),
                species,
                escape(&owner),
                p.id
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
                    c.id,
                    escape(&c.full_name)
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
                          hx-swap='none' 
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
                <a href="/api/patients/{}/export-pdf" 
   style="display: inline-block; margin-top: 0.5rem; padding: 0.5rem 1rem; background-color: #3182ce; color: white; border-radius: 6px; text-decoration: none; font-size: 0.9rem;">
    📄 Exportar Ficha PDF
</a>
                "#,
                escape(&patient.name),
                species_name,
                patient.id,
                species_name,
                escape(patient.breed.as_deref().unwrap_or("-")),
                sexo,
                patient.weight.unwrap_or(0.0),
                patient.id,
                client_options,
                patient.id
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
/// Endpoint GET /api/patients/:id/export-pdf
/// Genera un PDF con la ficha clínica del paciente.
pub async fn export_patient_pdf(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
) -> Response {
    let patient_id = id;

    // Buscar datos del paciente
    let patient = sqlx::query!(
        "SELECT name, species_id, breed, sex, weight, created_at FROM patients WHERE id = ?",
        patient_id
    )
    .fetch_one(&pool)
    .await;

    let patient = match patient {
        Ok(p) => p,
        Err(_) => return (StatusCode::NOT_FOUND, "Paciente no encontrado").into_response(),
    };

    // Buscar historial de consultas
    let consultations = sqlx::query!(
        "SELECT consultation_date, reason, diagnosis, weight FROM consultations WHERE patient_id = ? ORDER BY consultation_date DESC",
        patient_id
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    // Construir el PDF
    let mut doc = PdfDocument::new(&format!("Ficha Clínica - {}", patient.name));

    let mut ops = Vec::new();

    // Título
    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(270.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::HelveticaBold),
        size: Pt(18.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!("Ficha Clínica: {}", patient.name))],
    });
    ops.push(Op::EndTextSection);

    // Datos del paciente
    let species = if patient.species_id == "sp_dog" {
        "Perro"
    } else {
        "Gato"
    };
    let sexo = if patient.sex.as_deref() == Some("M") {
        "Macho"
    } else {
        "Hembra"
    };
    let breed = patient.breed.unwrap_or_else(|| "-".to_string());
    let weight = patient.weight.unwrap_or(0.0);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(255.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
        size: Pt(11.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!(
            "Especie: {} | Raza: {} | Sexo: {} | Peso: {:.1} kg",
            species, breed, sexo, weight
        ))],
    });
    ops.push(Op::EndTextSection);

    // Línea separadora
    ops.push(Op::SetOutlineColor {
        col: Color::Rgb(Rgb::new(0.8, 0.8, 0.8, None)),
    });
    ops.push(Op::SetOutlineThickness { pt: Pt(0.5) });
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint {
                    p: Point::new(Mm(20.0), Mm(248.0)),
                    bezier: false,
                },
                LinePoint {
                    p: Point::new(Mm(190.0), Mm(248.0)),
                    bezier: false,
                },
            ],
            is_closed: false,
        },
    });

    // Historial de consultas
    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(240.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::HelveticaBold),
        size: Pt(13.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text("Historial de Consultas".to_string())],
    });
    ops.push(Op::EndTextSection);

    let mut y = 230.0;
    if consultations.is_empty() {
        ops.push(Op::StartTextSection);
        ops.push(Op::SetTextCursor {
            pos: Point::new(Mm(20.0), Mm(y)),
        });
        ops.push(Op::SetFont {
            font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
            size: Pt(10.0),
        });
        ops.push(Op::ShowText {
            items: vec![TextItem::Text("Sin consultas registradas.".to_string())],
        });
        ops.push(Op::EndTextSection);
    } else {
        for c in consultations {
            if y < 30.0 {
                break; // Evitar salir de la página
            }
            let diag = c.diagnosis.unwrap_or_else(|| "-".to_string());
            let fecha = &c.consultation_date[..10]; // Solo la fecha (YYYY-MM-DD)

            ops.push(Op::StartTextSection);
            ops.push(Op::SetTextCursor {
                pos: Point::new(Mm(20.0), Mm(y)),
            });
            ops.push(Op::SetFont {
                font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
                size: Pt(10.0),
            });
            ops.push(Op::ShowText {
                items: vec![TextItem::Text(format!(
                    "{} - Motivo: {} | Diagnóstico: {}",
                    fecha, c.reason, diag
                ))],
            });
            ops.push(Op::EndTextSection);
            y -= 8.0;
        }
    }

    let page = PdfPage::new(Mm(210.0), Mm(297.0), ops);
    let mut warnings = Vec::new();
    let pdf_bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut warnings);

    // 4. Devolver el PDF como respuesta
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/pdf")],
        [(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"ficha_{}.pdf\"", patient.name),
        )],
        pdf_bytes,
    )
        .into_response()
}
