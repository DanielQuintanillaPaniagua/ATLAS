pub mod config;
pub mod identity;
pub mod infrastructure;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("========================================");

    let pool = infrastructure::database::init_db(&cfg.database.path).await?;
    println!("  Base de datos lista.");

    println!("  Intentando crear usuario semilla...");
    match identity::repository::create_user(
        &pool,
        "admin@atlas.com",
        "admin",
        "superpassword123",
        "Administrador del Sistema",
    )
    .await
    {
        Ok(id) => println!("  ✅ Usuario creado con ID: {}", id),
        Err(e) => println!("  ⚠️ No se creó (quizás ya existe): {}", e),
    }

    println!("========================================");
    Ok(())
}
