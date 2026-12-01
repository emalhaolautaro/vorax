use serde::{Deserialize, Serialize};

/// Los 6 módulos temáticos unificados de la grilla 3×2.
/// Desactivar un módulo oculta su tarjeta y evita consultar sus sensores en `SystemMonitor`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MetricsConfig {
    pub cpu: bool,
    pub ram: bool,
    pub gpu: bool,
    pub network: bool,
    pub disk: bool,
    pub battery: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            cpu: true,
            ram: true,
            gpu: true,
            network: true,
            disk: true,
            battery: true,
        }
    }
}

impl MetricsConfig {
    /// True si hace falta consultar GPU/VRAM (`nvidia-smi` / DRM).
    pub fn needs_gpu_query(&self) -> bool {
        self.gpu
    }
}
