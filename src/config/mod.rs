use std::fs;
use std::path::Path;

use serde::Deserialize;

pub const CONFIG_FILE: &str = "config.toml";
/// Clave de ejemplo: es pública, así que nunca se acepta.
pub const DEFAULT_API_KEY: &str = "cambia_esta_clave";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub app: AppSection,
    pub server: ServerSection,
    pub database: DatabaseSection,
    pub integrations: IntegrationsSection,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppSection {
    pub name: String,
    pub environment: Environment,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerSection {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseSection {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Development,
    Production,
}

impl Default for AppSection {
    fn default() -> Self {
        Self {
            name: "ATLAS".to_string(),
            environment: Environment::Development,
        }
    }
}

impl Default for ServerSection {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
        }
    }
}

impl Default for DatabaseSection {
    fn default() -> Self {
        Self {
            path: "atlas.db".to_string(),
        }
    }
}

pub fn load() -> Result<AppConfig, ConfigError> {
    let path = Path::new(CONFIG_FILE);

    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let contents = fs::read_to_string(path).map_err(ConfigError::Io)?;
    let config: AppConfig = toml::from_str(&contents).map_err(ConfigError::Parse)?;

    Ok(config)
}

#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse(toml::de::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "error de E/S leyendo {CONFIG_FILE}: {e}"),
            ConfigError::Parse(e) => write!(f, "error de parseo en {CONFIG_FILE}: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_expected_values() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.app.name, "ATLAS");
        assert_eq!(cfg.server.port, 8080);
        assert_eq!(cfg.database.path, "atlas.db");
        assert_eq!(cfg.app.environment, Environment::Development);
    }

    #[test]
    fn config_file_constant_is_correct() {
        assert_eq!(CONFIG_FILE, "config.toml");
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct IntegrationsSection {
    pub api_key: String,
}

impl Default for IntegrationsSection {
    fn default() -> Self {
        Self {
            api_key: DEFAULT_API_KEY.to_string(),
        }
    }
}
