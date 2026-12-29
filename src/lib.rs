pub mod api;
pub mod appointments;
pub mod clients;
pub mod config;
pub mod consultations;
pub mod finance;
pub mod identity;
pub mod infrastructure;
pub mod inventory;
pub mod organization;
pub mod patients;

use askama::Template;
use axum::{
    Extension, Router, middleware,
    response::Html,
    routing::{get, post},
};
use sqlx::SqlitePool;
use tower_http::services::ServeDir;

// --- PLANTILLAS ---
#[derive(Template)]
#[template(path = "patients.html")]
struct PatientsTemplate;

#[derive(Template)]
#[template(path = "clients.html")]
struct ClientsTemplate;

#[derive(Template)]
#[template(path = "appointments.html")]
struct AppointmentsTemplate;

#[derive(Template)]
#[template(path = "consultations.html")]
struct ConsultationsTemplate;

#[derive(Template)]
#[template(path = "inventory.html")]
struct InventoryTemplate;

#[derive(Template)]
#[template(path = "finance.html")]
struct FinanceTemplate;

#[derive(Template)]
#[template(path = "settings.html")]
struct SettingsTemplate;
#[derive(Template)]
#[template(path = "users.html")]
struct UsersTemplate;

// --- HANDLERS ---
async fn patients_page() -> Html<String> {
    Html(
        PatientsTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn clients_page() -> Html<String> {
    Html(
        ClientsTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn appointments_page() -> Html<String> {
    Html(
        AppointmentsTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn consultations_page() -> Html<String> {
    Html(
        ConsultationsTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn inventory_page() -> Html<String> {
    Html(
        InventoryTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn finance_page() -> Html<String> {
    Html(
        FinanceTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn settings_page() -> Html<String> {
    Html(
        SettingsTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}
async fn users_page() -> Html<String> {
    Html(
        UsersTemplate
            .render()
            .unwrap_or_else(|_| "Error".to_string()),
    )
}

/// Crea los datos iniciales solo si la base está vacía.
pub async fn seed(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    let organizations: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM organizations")
        .fetch_one(pool)
        .await?;
    if organizations > 0 {
        return Ok(());
    }

    let existing: Option<String> =
        sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
            .fetch_optional(pool)
            .await?;

    let admin_id = match existing {
        Some(id) => id,
        None => {
            identity::repository::create_user(
                pool,
                "admin@atlas.com",
                "admin",
                "superpassword123",
                "Administrador del Sistema",
            )
            .await?
        }
    };

    organization::repository::create_tenant_with_admin(
        pool,
        "Clínica Veterinaria Central",
        "Sucursal Principal",
        &admin_id,
    )
    .await?;

    sqlx::query("UPDATE users SET role = 'admin' WHERE id = ?")
        .bind(&admin_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Obliga a cambiar la contraseña a quien todavía use la de fábrica.
pub async fn flag_default_password(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    if identity::repository::verify_password(pool, "admin", "superpassword123").await? {
        sqlx::query("UPDATE users SET must_change_password = 1 WHERE username = 'admin'")
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("========================================");

    let pool = infrastructure::database::init_db(&cfg.database.path).await?;
    println!("  Base de datos lista.");

    seed(&pool).await?;
    flag_default_password(&pool).await?;
    if cfg.integrations.api_key == config::DEFAULT_API_KEY {
        println!("  ⚠️ El bot está desactivado: define una api_key propia en config.toml.");
    }

    let app = build_router_with_key(pool, cfg.integrations.api_key.clone());
    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", cfg.server.host, cfg.server.port)).await?;

    println!(
        "  🚀 Servidor escuchando en http://{}",
        listener.local_addr()?
    );
    println!("========================================");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;

    Ok(())
}

/// Arma todas las rutas. Está separado de `run` para poder probarlo sin abrir un puerto.
pub fn build_router(pool: SqlitePool) -> Router {
    let api_key = config::load().unwrap_or_default().integrations.api_key;
    build_router_with_key(pool, api_key)
}

/// Igual que `build_router`, pero con la clave del bot indicada.
pub fn build_router_with_key(pool: SqlitePool, api_key: String) -> Router {
    // --- RUTAS PÚBLICAS (sin autenticación) ---
    let public_routes = Router::new()
        .route("/", get(api::auth::index))
        .route("/api/login", post(api::auth::login))
        .route("/logout", get(api::auth::logout))
        .route("/api/nav", get(api::auth_middleware::get_nav))
        .route(
            "/api/integrations/appointment",
            post(api::integrations::create_appointment_from_bot),
        )
        .route(
            "/api/integrations/availability",
            get(api::integrations::check_availability),
        )
        .route("/api/me", get(api::auth::get_me));
    // --- RUTAS PROTEGIDAS (requieren sesión) ---
    let protected_routes = Router::new()
        .route("/dashboard", get(api::auth::get_dashboard))
        .route("/api/dashboard/stats", get(api::dashboard::get_stats))
        .route("/api/notifications", get(api::dashboard::get_notifications))
        .route("/patients", get(patients_page))
        .route("/clients", get(clients_page))
        .route("/appointments", get(appointments_page))
        .route("/consultations", get(consultations_page))
        .route("/inventory", get(inventory_page))
        .route("/finance", get(finance_page))
        .route("/settings", get(settings_page))
        .route("/api/patients", get(api::patient_admin::list))
        .route(
            "/api/patients/archived",
            get(api::patient_admin::list_archived),
        )
        .route(
            "/api/patients/:id/edit",
            get(api::patient_admin::edit_form).post(api::patient_admin::update),
        )
        .route(
            "/api/patients/:id/archive",
            post(api::patient_admin::archive),
        )
        .route(
            "/api/patients/:id/restore",
            post(api::patient_admin::restore),
        )
        .route("/api/patients", post(api::patients::create_patient))
        .route("/api/patients/:id", get(api::patients::get_patient))
        .route("/api/patients/link", post(api::patients::link_owner))
        .route(
            "/api/patients/:id/export-pdf",
            get(api::patients::export_patient_pdf),
        )
        .route("/api/clients", get(api::records::list_clients))
        .route("/api/clients/archived", get(api::records::archived_clients))
        .route(
            "/api/clients/:id/edit",
            get(api::records::edit_client_form).post(api::records::update_client),
        )
        .route(
            "/api/clients/:id/archive",
            post(api::records::archive_client),
        )
        .route(
            "/api/clients/:id/restore",
            post(api::records::restore_client),
        )
        .route("/api/clients", post(api::clients::create_client))
        .route("/api/clients/:id", get(api::clients::get_client))
        .route(
            "/api/appointments",
            get(api::appointments::list_appointments_html),
        )
        .route(
            "/api/appointments",
            post(api::appointments::create_appointment),
        )
        .route(
            "/api/consultations",
            get(api::consultations::list_consultations_html),
        )
        .route(
            "/api/consultations",
            post(api::consultations::create_consultation),
        )
        .route("/api/inventory", get(api::records::list_products))
        .route(
            "/api/inventory/archived",
            get(api::records::archived_products),
        )
        .route(
            "/api/inventory/:id/edit",
            get(api::records::edit_product_form).post(api::records::update_product),
        )
        .route(
            "/api/inventory/:id/archive",
            post(api::records::archive_product),
        )
        .route(
            "/api/inventory/:id/restore",
            post(api::records::restore_product),
        )
        .route("/api/inventory", post(api::inventory::create_product))
        .route("/api/finance", get(api::finance::list_invoices_html))
        .route("/api/finance", post(api::finance::create_invoice))
        .route(
            "/api/users",
            get(api::users::list_users).post(api::users::create_user),
        )
        .route(
            "/api/settings/password",
            post(api::settings::change_password),
        )
        .route("/api/settings/clinic", get(api::settings::get_clinic_info))
        .route("/api/finance/:id/pay", post(api::finance::pay_invoice))
        .route(
            "/api/finance/:id/export-pdf",
            get(api::finance::export_invoice_pdf),
        )
        .route(
            "/api/appointments/:id/edit",
            get(api::appointments::reschedule_form).post(api::appointments::reschedule),
        )
        .route(
            "/api/appointments/:id/status",
            post(api::appointments::update_appointment_status),
        )
        .route(
            "/api/appointments/:id/complete",
            post(api::appointments::complete_appointment),
        )
        .route(
            "/api/finance/report-pdf",
            get(api::finance::export_report_pdf),
        )
        .route("/users", get(users_page));

    // `route_layer` aplica el middleware a todas las rutas declaradas arriba.
    let protected_routes = protected_routes.route_layer(middleware::from_fn_with_state(
        pool.clone(),
        api::auth_middleware::require_auth,
    ));

    public_routes
        .merge(protected_routes)
        .layer(Extension(api::integrations::ApiKey(api_key)))
        .layer(middleware::from_fn(api::rate_limit::rate_limit))
        .fallback_service(ServeDir::new("frontend"))
        .with_state(pool)
}
