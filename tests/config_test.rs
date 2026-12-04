use atlas::config::{AppConfig, Environment};

#[test]
fn public_api_exposes_defaults() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.app.name, "ATLAS");
    assert_eq!(cfg.app.environment, Environment::Development);
}
