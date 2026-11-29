use crate::config::{DisplayConfig, ThresholdsConfig};
use crate::i18n;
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
}

/// Decide el estado de VØRAX usando los umbrales e idioma/unidad configurados.
pub fn evaluate_mood(
    stats: &SystemStats,
    thresholds: &ThresholdsConfig,
    display: &DisplayConfig,
) -> (Mood, String) {
    let lang = display.language;

    // 1. Asustado: pico fuerte de CPU o batería crítica desconectada
    if stats.cpu_percent >= thresholds.cpu_scared {
        return (Mood::Scared, i18n::reason_cpu_spike(lang, stats.cpu_percent));
    }
    if let Some(bat) = stats.battery_percent
        && !stats.battery_charging
        && bat <= thresholds.battery_scared
    {
        return (Mood::Scared, i18n::reason_battery_critical(lang, bat));
    }

    // 2. Derretido: temperatura alta
    if let Some(temp) = stats.temp_celsius
        && temp >= thresholds.temp_melted_c
    {
        return (
            Mood::Melted,
            i18n::reason_melted(lang, temp, display.temp_unit),
        );
    }

    // 3. Mareado: RAM muy cargada
    if stats.ram_percent >= thresholds.ram_dizzy {
        return (Mood::Dizzy, i18n::reason_ram_high(lang, stats.ram_percent));
    }

    // 4. Cansado: muchas horas prendida la PC o batería baja
    let uptime_hours = stats.uptime_secs / 3600;
    if uptime_hours >= thresholds.uptime_tired_hours {
        return (Mood::Tired, i18n::reason_uptime_long(lang, uptime_hours));
    }
    if let Some(bat) = stats.battery_percent
        && !stats.battery_charging
        && bat <= thresholds.battery_tired
    {
        return (Mood::Tired, i18n::reason_battery_low(lang, bat));
    }

    // 5. Dormido: ventana horaria nocturna configurable
    let hour = Local::now().hour();
    if thresholds.is_sleep_hour(hour) {
        return (Mood::Sleep, i18n::reason_sleep(lang, hour));
    }

    // 6. Reposo normal
    (Mood::Idle, i18n::reason_idle(lang))
}
