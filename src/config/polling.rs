use serde::{Deserialize, Serialize};

/// Intervalos de actualización en segundos.
/// Aumentar `idle_secs` reduce aún más los despertares de CPU cuando el popup está cerrado.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PollingConfig {
    /// Segundos entre lecturas con el popup cerrado (solo actualiza el sprite del panel)
    pub idle_secs: u64,
    /// Segundos entre lecturas con el popup abierto (actualiza tarjetas y sparklines)
    pub popup_secs: u64,
}

impl Default for PollingConfig {
    fn default() -> Self {
        Self {
            idle_secs: 3,
            popup_secs: 2,
        }
    }
}

impl PollingConfig {
    pub fn effective_idle_secs(&self) -> u64 {
        self.idle_secs.clamp(1, 60)
    }

    pub fn effective_popup_secs(&self) -> u64 {
        self.popup_secs.clamp(1, 30)
    }
}
