pub mod api;
pub mod config;
pub mod identity;
pub mod infrastructure;
pub mod organization;

use axum::{Router, routing::post};

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Cargar configuración
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("========================================");

    // 2. Iniciar base de datos (solo una vez)
    let pool = infrastructure::database::init_db(&cfg.database.path).await?;
    println!("  Base de datos lista.");

    // 3. Ejecutar Seed (Usuario + Organización)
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
            // Si el usuario ya existe, buscamos su ID
            let row = sqlx::query!("SELECT id FROM users WHERE username = 'admin'")
                .fetch_one(&pool)
                .await?;
            row.id
        }
    };

    // Creamos la organización vinculada al admin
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

    // 4. Configurar el servidor web Axum
    let app = Router::new()
        .route("/api/login", post(api::auth::login))
        .with_state(pool); // Compartir el pool con la API

    // 5. Iniciar el servidor en el puerto configurado (8080)
    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", cfg.server.host, cfg.server.port)).await?;

    println!(
        "  🚀 Servidor escuchando en http://{}",
        listener.local_addr()?
    );
    println!("========================================");

    // 6. Arrancar el bucle infinito del servidor
    axum::serve(listener, app).await?;

    Ok(())
}
