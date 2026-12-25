use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::api::auth_middleware::get_user_from_cookie;
use crate::api::auth_middleware::require_role;
use crate::finance::repository;
use crate::identity::model::User;
use axum::extract::{Extension, Path};
use axum::http::header;
use printpdf::*;

#[derive(Deserialize)]
pub struct NewInvoiceForm {
    pub client_id: String,
    pub amount: String,
}

/// Endpoint GET /api/finance
pub async fn list_invoices_html(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    // Verificar rol
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if !["admin", "vet"].contains(&user.role.as_str()) {
        return (StatusCode::FORBIDDEN, "No tienes acceso a finanzas").into_response();
    }

    let invoices = sqlx::query!(
        r#"
        SELECT i.id, i.amount, i.status, i.created_at, c.full_name as client_name
        FROM invoices i
        JOIN clients c ON i.client_id = c.id
        ORDER BY i.created_at DESC
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Fecha</th><th>Cliente</th><th>Monto</th><th>Estado</th><th>Acciones</th></tr></thead><tbody>",
    );
    if invoices.is_empty() {
        html.push_str(
            "<tr><td colspan='5' style='text-align:center;'>No hay facturas registradas.</td></tr>",
        );
    } else {
        for i in invoices {
            let status_class = if i.status == "pending" {
                "status-pending"
            } else {
                "status-completed"
            };
            let status_text = if i.status == "pending" {
                "Pendiente"
            } else {
                "Pagada"
            };

            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td>
                    <td><strong>{}</strong></td>
                    <td>${:.2}</td>
                    <td><span class='{}'>{}</span></td>
                    <td>
                        <a href="/api/finance/{}/export-pdf" style="background-color: #3182ce; color: white; padding: 0.4rem 0.8rem; border-radius: 4px; text-decoration: none; font-size: 0.85rem;">
                            📄 PDF
                        </a>
                    </td>
                </tr>"#,
                i.created_at,
                escape(&i.client_name),
                i.amount, status_class, status_text, i.id
            ));
        }
    }
    html.push_str("</tbody></table>");

    // OOB: clientes para el desplegable
    let clients = sqlx::query!("SELECT id, full_name FROM clients")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut options = String::new();
    for c in clients {
        options.push_str(&format!(
            "<option value='{}'>{}</option>",
            c.id,
            escape(&c.full_name)
        ));
    }
    html.push_str(&format!(
        "<div id='client-options' hx-swap-oob='innerHTML'>{}</div>",
        options
    ));

    Html(html).into_response()
}

/// Endpoint POST /api/finance
pub async fn create_invoice(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    Form(payload): Form<NewInvoiceForm>,
) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if !["admin", "vet"].contains(&user.role.as_str()) {
        return (
            StatusCode::FORBIDDEN,
            "No tienes permiso para crear facturas",
        )
            .into_response();
    }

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

    let amount = payload.amount.parse::<f64>().unwrap_or(0.0);
    let result = repository::create_invoice(&pool, &org_id, &payload.client_id, amount).await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "invoiceCreated")]).into_response(),
        Err(e) => {
            println!("Error al crear factura: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
/// Endpoint GET /api/finance/:id/export-pdf
pub async fn export_invoice_pdf(
    Path(id): Path<String>,
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Response {
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return denied.into_response();
    }

    // Buscar la factura con su cliente
    let invoice = sqlx::query!(
        r#"
        SELECT i.id, i.amount, i.status, i.created_at, c.full_name as client_name
        FROM invoices i
        JOIN clients c ON i.client_id = c.id
        WHERE i.id = ?
        "#,
        id
    )
    .fetch_one(&pool)
    .await;

    let inv = match invoice {
        Ok(i) => i,
        Err(_) => return (StatusCode::NOT_FOUND, "Factura no encontrada").into_response(),
    };

    // Construir PDF
    let mut doc = PdfDocument::new(&format!("Factura {}", inv.id));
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
        items: vec![TextItem::Text(format!("Factura: {}", inv.id))],
    });
    ops.push(Op::EndTextSection);

    // Datos
    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(255.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
        size: Pt(11.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!("Cliente: {}", inv.client_name))],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(245.0)),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!("Fecha: {}", inv.created_at))],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(230.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::HelveticaBold),
        size: Pt(14.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!("Monto: ${:.2}", inv.amount))],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(215.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
        size: Pt(11.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!("Estado: {}", inv.status))],
    });
    ops.push(Op::EndTextSection);

    let page = PdfPage::new(Mm(210.0), Mm(297.0), ops);
    let mut warnings = Vec::new();
    let pdf_bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut warnings);

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/pdf")],
        [(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"factura_{}.pdf\"", inv.id),
        )],
        pdf_bytes,
    )
        .into_response()
}

/// Endpoint GET /api/finance/report-pdf
/// Genera un PDF con el resumen de ingresos del mes.
pub async fn export_report_pdf(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Response {
    if let Err(denied) = require_role(&user, &["admin", "vet"]) {
        return denied.into_response();
    }

    // 1. Obtener datos
    let total_invoices: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    let total_amount: f64 = sqlx::query_scalar("SELECT COALESCE(SUM(amount), 0.0) FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap_or(0.0);

    let pending_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoices WHERE status = 'pending'")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    // 2. Construir PDF
    let mut doc = PdfDocument::new("Reporte de Ingresos");
    let mut ops = Vec::new();

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(270.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::HelveticaBold),
        size: Pt(18.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text("Reporte de Ingresos - ATLAS".to_string())],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(250.0)),
    });
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
        size: Pt(12.0),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!(
            "Total facturas: {}",
            total_invoices
        ))],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(240.0)),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!(
            "Total ingresos: ${:.2}",
            total_amount
        ))],
    });
    ops.push(Op::EndTextSection);

    ops.push(Op::StartTextSection);
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(20.0), Mm(230.0)),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(format!(
            "Facturas pendientes: {}",
            pending_count
        ))],
    });
    ops.push(Op::EndTextSection);

    let page = PdfPage::new(Mm(210.0), Mm(297.0), ops);
    let mut warnings = Vec::new();
    let pdf_bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut warnings);

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/pdf")],
        [(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"reporte_ingresos.pdf\"",
        )],
        pdf_bytes,
    )
        .into_response()
}
