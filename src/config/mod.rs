pub mod display;
pub mod metrics;
pub mod polling;
pub mod thresholds;

pub use display::DisplayConfig;
pub use metrics::MetricsConfig;
pub use polling::PollingConfig;
pub use thresholds::ThresholdsConfig;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Configuración raíz de VØRAX persistida en `~/.config/vorax/config.toml`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VoraxConfig {
    pub thresholds: ThresholdsConfig,
    pub polling: PollingConfig,
    pub metrics: MetricsConfig,
    pub display: DisplayConfig,
}

impl VoraxConfig {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("vorax")
            .join("config.toml")
    }

    /// Carga la configuración desde disco; si no existe, crea una con valores por defecto.
    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(cfg) = toml::from_str::<Self>(&raw)
        {
            return cfg;
        }
        let cfg = Self::default();
        let _ = cfg.save();
        cfg
    }

    /// Guarda la configuración actual en `~/.config/vorax/config.toml`.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Error creando directorio: {e}"))?;
        }
        let body = toml::to_string_pretty(self)
            .map_err(|e| format!("Error serializando config: {e}"))?;
        fs::write(&path, body).map_err(|e| format!("Error escribiendo config: {e}"))
    }
}
