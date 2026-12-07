pub mod api;
pub mod config;
pub mod identity;
pub mod infrastructure;
pub mod organization;

use axum::{
    Router,
    routing::{get, post},
};
use tower_http::services::ServeDir;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("========================================");

    let pool = infrastructure::database::init_db(&cfg.database.path).await?;
    println!("  Base de datos lista.");

    println!("  Ejecutando Seed de prueba...");
    let admin_id = match identity::repository::create_user(
        &pool,
        "admin@atlas.com",
        "admin",
        "superpassword123",
        "Administrador del Sistema",
    )
    .await
    {
        Ok(id) => id,
        Err(_) => {
            let row = sqlx::query!("SELECT id FROM users WHERE username = 'admin'")
                .fetch_one(&pool)
                .await?;
            row.id
        }
    };

    match organization::repository::create_tenant_with_admin(
        &pool,
        "Clínica Veterinaria Central",
        "Sucursal Principal",
        &admin_id,
    )
    .await
    {
        Ok(_) => println!("  ✅ Organización y Admin vinculados exitosamente."),
        Err(_) => println!("  ⚠️ La organización ya existe, continuando..."),
    }

    // --- CONFIGURACIÓN DEL SERVIDOR ---
    let app = Router::new()
        .route("/", get(api::auth::index))
        .route("/api/login", post(api::auth::login))
        .route("/api/dashboard/stats", get(api::dashboard::get_stats))
        .route("/dashboard", get(api::auth::get_dashboard))
        .fallback_service(ServeDir::new("frontend"))
        .with_state(pool);

    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", cfg.server.host, cfg.server.port)).await?;

    println!(
        "  🚀 Servidor escuchando en http://{}",
        listener.local_addr()?
    );
    println!("========================================");

    axum::serve(listener, app).await?;

    Ok(())
}
