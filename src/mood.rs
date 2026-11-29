use crate::config::ThresholdsConfig;
use crate::system::SystemStats;
use chrono::{Local, Timelike};

/// Los 6 estados visuales de VØRAX (cada uno mapea a un PNG en `assets/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Idle,
    Melted,
    Dizzy,
    Tired,
    Scared,
    Sleep,
}

impl Mood {
    pub const ALL: [Mood; 6] = [
        Mood::Idle,
        Mood::Melted,
        Mood::Dizzy,
        Mood::Tired,
        Mood::Scared,
        Mood::Sleep,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mood::Idle => "Tranqui",
            Mood::Melted => "Derretido",
            Mood::Dizzy => "Mareado",
            Mood::Tired => "Cansado",
            Mood::Scared => "Asustado",
            Mood::Sleep => "Dormido",
        }
    }
}

/// Decide el estado de VØRAX usando los umbrales configurados y devuelve `(Mood, motivo legible)`.
pub fn evaluate_mood(stats: &SystemStats, thresholds: &ThresholdsConfig) -> (Mood, String) {
    // 1. Asustado: pico fuerte de CPU o batería crítica desconectada
    if stats.cpu_percent >= thresholds.cpu_scared {
        return (
            Mood::Scared,
            format!("¡Pico de CPU al {:.0}%!", stats.cpu_percent),
        );
    }
    if let Some(bat) = stats.battery_percent
        && !stats.battery_charging
        && bat <= thresholds.battery_scared
    {
        return (Mood::Scared, format!("¡Batería crítica ({bat}%)!"));
    }

    // 2. Derretido: temperatura alta
    if let Some(temp) = stats.temp_celsius
        && temp >= thresholds.temp_melted_c
    {
        return (Mood::Melted, format!("Me derrito... {temp:.0}°C"));
    }

    // 3. Mareado: RAM muy cargada
    if stats.ram_percent >= thresholds.ram_dizzy {
        return (Mood::Dizzy, format!("RAM al {:.0}%...", stats.ram_percent));
    }

    // 4. Cansado: muchas horas prendida la PC o batería baja
    let uptime_hours = stats.uptime_secs / 3600;
    if uptime_hours >= thresholds.uptime_tired_hours {
        return (
            Mood::Tired,
            format!("Llevamos {uptime_hours}h sin parar..."),
        );
    }
    if let Some(bat) = stats.battery_percent
        && !stats.battery_charging
        && bat <= thresholds.battery_tired
    {
        return (Mood::Tired, format!("Poca energía ({bat}%)"));
    }

    // 5. Dormido: ventana horaria nocturna configurable
    let hour = Local::now().hour();
    if thresholds.is_sleep_hour(hour) {
        return (Mood::Sleep, format!("Madrugada ({hour:02}h)... Zzz"));
    }

    // 6. Reposo normal
    (Mood::Idle, "Todo tranquilo ✨".to_string())
}
