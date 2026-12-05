pub mod config;
pub mod infrastructure;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("  Entorno: {:?}", cfg.app.environment);
    println!("========================================");

    println!("  Conectando a BD: {}", cfg.database.path);
    let _pool = infrastructure::database::init_db(&cfg.database.path).await?; // <-- Usamos .await
    println!("  Base de datos lista.");
    println!("========================================");

    Ok(())
}
