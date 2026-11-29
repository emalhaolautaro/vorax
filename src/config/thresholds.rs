use serde::{Deserialize, Serialize};

/// Umbrales configurables que disparan cada estado de VØRAX.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThresholdsConfig {
    /// % de CPU para activar `Scared` (Asustado)
    pub cpu_scared: f32,
    /// % de RAM para activar `Dizzy` (Mareado)
    pub ram_dizzy: f32,
    /// Temperatura de CPU en °C para activar `Melted` (Derretido)
    pub temp_melted_c: f32,
    /// Horas de uptime para activar `Tired` (Cansado)
    pub uptime_tired_hours: u64,
    /// % de batería (sin cargador) para activar `Tired`
    pub battery_tired: u8,
    /// % de batería (sin cargador) para activar `Scared`
    pub battery_scared: u8,
    /// Hora de inicio del modo `Sleep` (0..23)
    pub sleep_start_hour: u32,
    /// Hora de fin del modo `Sleep` (0..23, exclusivo)
    pub sleep_end_hour: u32,
}

impl Default for ThresholdsConfig {
    fn default() -> Self {
        Self {
            cpu_scared: 85.0,
            ram_dizzy: 80.0,
            temp_melted_c: 72.0,
            uptime_tired_hours: 6,
            battery_tired: 30,
            battery_scared: 20,
            sleep_start_hour: 1,
            sleep_end_hour: 6,
        }
    }
}

impl ThresholdsConfig {
    /// Verifica si `hour` (0..23) cae dentro de la ventana nocturna (soporta cruces de medianoche, ej. 23..6).
    pub fn is_sleep_hour(&self, hour: u32) -> bool {
        if self.sleep_start_hour == self.sleep_end_hour {
            return false;
        }
        if self.sleep_start_hour < self.sleep_end_hour {
            hour >= self.sleep_start_hour && hour < self.sleep_end_hour
        } else {
            hour >= self.sleep_start_hour || hour < self.sleep_end_hour
        }
    }
}
