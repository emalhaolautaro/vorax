use serde::{Deserialize, Serialize};

/// Métricas activas: desactivar una tarjeta también evita consultar ese sensor en `SystemMonitor`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MetricsConfig {
    pub cpu: bool,
    pub gpu: bool,
    pub network: bool,
    pub ram: bool,
    pub vram: bool,
    pub swap: bool,
    pub disk: bool,
    pub storage: bool,
    pub battery: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            cpu: true,
            gpu: true,
            network: true,
            ram: true,
            vram: true,
            swap: true,
            disk: true,
            storage: true,
            battery: true,
        }
    }
}

impl MetricsConfig {
    /// True si hace falta consultar `nvidia-smi` / DRM (GPU o VRAM activos).
    pub fn needs_gpu_query(&self) -> bool {
        self.gpu || self.vram
    }
}
