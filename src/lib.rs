pub mod config;
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("========================================");
    println!("  {} v{}", cfg.app.name, env!("CARGO_PKG_VERSION"));
    println!("  Animal Treatment, Logistics & Admin");
    println!("  Entorno: {:?}", cfg.app.environment);
    println!("========================================");
    println!("  Server: {}:{}", cfg.server.host, cfg.server.port);
    println!("  DB:     {}", cfg.database.path);
    println!("========================================");

    Ok(())
}
