use crate::config::display::{Language, TempUnit};
use crate::mood::Mood;

pub fn mood_label(lang: Language, mood: Mood) -> &'static str {
    match (lang, mood) {
        (Language::Es, Mood::Idle) => "Tranqui",
        (Language::Es, Mood::Melted) => "Derretido",
        (Language::Es, Mood::Dizzy) => "Mareado",
        (Language::Es, Mood::Tired) => "Cansado",
        (Language::Es, Mood::Scared) => "Asustado",
        (Language::Es, Mood::Sleep) => "Dormido",
        (Language::En, Mood::Idle) => "Chill",
        (Language::En, Mood::Melted) => "Melted",
        (Language::En, Mood::Dizzy) => "Dizzy",
        (Language::En, Mood::Tired) => "Tired",
        (Language::En, Mood::Scared) => "Scared",
        (Language::En, Mood::Sleep) => "Sleepy",
    }
}

pub fn manual_reason(lang: Language, mood: Mood) -> String {
    format!("{} (manual)", mood_label(lang, mood))
}

pub fn reason_cpu_spike(lang: Language, pct: f32) -> String {
    match lang {
        Language::Es => format!("¡Pico de CPU al {pct:.0}%!"),
        Language::En => format!("CPU spike at {pct:.0}%!"),
    }
}

pub fn reason_battery_critical(lang: Language, bat: u8) -> String {
    match lang {
        Language::Es => format!("¡Batería crítica ({bat}%)!"),
        Language::En => format!("Critical battery ({bat}%)!"),
    }
}

pub fn reason_melted(lang: Language, temp_c: f32, unit: TempUnit) -> String {
    let t = unit.format(temp_c);
    match lang {
        Language::Es => format!("Me derrito... {t}"),
        Language::En => format!("Melting... {t}"),
    }
}

pub fn reason_ram_high(lang: Language, pct: f32) -> String {
    match lang {
        Language::Es => format!("RAM al {pct:.0}%..."),
        Language::En => format!("RAM at {pct:.0}%..."),
    }
}

pub fn reason_uptime_long(lang: Language, hours: u64) -> String {
    match lang {
        Language::Es => format!("Llevamos {hours}h sin parar..."),
        Language::En => format!("Running {hours}h straight..."),
    }
}

pub fn reason_battery_low(lang: Language, bat: u8) -> String {
    match lang {
        Language::Es => format!("Poca energía ({bat}%)"),
        Language::En => format!("Low battery ({bat}%)"),
    }
}

pub fn reason_sleep(lang: Language, hour: u32) -> String {
    match lang {
        Language::Es => format!("Madrugada ({hour:02}h)... Zzz"),
        Language::En => format!("Late night ({hour:02}h)... Zzz"),
    }
}

pub fn reason_idle(lang: Language) -> String {
    match lang {
        Language::Es => "Todo tranquilo ✨".to_string(),
        Language::En => "All chill ✨".to_string(),
    }
}

// ── Etiquetas de UI y Configuración ──────────────────────────────────────────

pub fn lbl_uptime(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Encendido",
        Language::En => "Uptime",
    }
}

pub fn lbl_power(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Energía",
        Language::En => "Power",
    }
}

pub fn lbl_charging(lang: Language) -> &'static str {
    match lang {
        Language::Es => "cargando",
        Language::En => "charging",
    }
}

pub fn lbl_battery(lang: Language) -> &'static str {
    match lang {
        Language::Es => "batería",
        Language::En => "battery",
    }
}

pub fn lbl_test_mood(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Probar estado:",
        Language::En => "Preview mood:",
    }
}

pub fn tab_general(lang: Language) -> &'static str {
    match lang {
        Language::Es => "General",
        Language::En => "General",
    }
}

pub fn tab_thresholds(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Umbrales",
        Language::En => "Thresholds",
    }
}

pub fn tab_metrics(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Métricas",
        Language::En => "Metrics",
    }
}

pub fn tab_sprites(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Sprites",
        Language::En => "Sprites",
    }
}

pub fn lbl_reset(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Restaurar",
        Language::En => "Reset",
    }
}

pub fn lbl_language(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Idioma:",
        Language::En => "Language:",
    }
}

pub fn lbl_temp_unit(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Temperatura:",
        Language::En => "Temperature:",
    }
}

pub fn lbl_idle_interval(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Refresco cerrado (ahorro CPU):",
        Language::En => "Closed refresh (CPU saver):",
    }
}

pub fn lbl_popup_interval(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Refresco con popup abierto:",
        Language::En => "Open popup refresh:",
    }
}

pub fn lbl_metrics_hint(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Desactivar una métrica evita consultar ese sensor:",
        Language::En => "Disabling a metric skips polling that sensor:",
    }
}

pub fn lbl_thr_cpu(lang: Language) -> &'static str {
    match lang {
        Language::Es => "CPU asustado:",
        Language::En => "CPU scared:",
    }
}

pub fn lbl_thr_ram(lang: Language) -> &'static str {
    match lang {
        Language::Es => "RAM mareado:",
        Language::En => "RAM dizzy:",
    }
}

pub fn lbl_thr_temp(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Temp derretido:",
        Language::En => "Temp melted:",
    }
}

pub fn lbl_thr_bat_low(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Batería baja:",
        Language::En => "Low battery:",
    }
}

pub fn lbl_thr_bat_crit(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Batería crítica:",
        Language::En => "Critical battery:",
    }
}

pub fn lbl_thr_uptime(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Horas cansado:",
        Language::En => "Tired uptime:",
    }
}

pub fn lbl_back(lang: Language) -> &'static str {
    match lang {
        Language::Es => "← Volver",
        Language::En => "← Back",
    }
}

pub fn lbl_loading(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Cargando...",
        Language::En => "Loading...",
    }
}

pub fn lbl_cpu_threads(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Uso por hilo",
        Language::En => "Per-thread usage",
    }
}

pub fn lbl_top_cpu_procs(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Top 5 procesos (CPU)",
        Language::En => "Top 5 processes (CPU)",
    }
}

pub fn lbl_ram_active(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Activa",
        Language::En => "Active",
    }
}

pub fn lbl_ram_cached(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Caché",
        Language::En => "Cache",
    }
}

pub fn lbl_top_ram_procs(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Top 5 procesos (RSS)",
        Language::En => "Top 5 processes (RSS)",
    }
}

pub fn lbl_gpu_none(lang: Language) -> &'static str {
    match lang {
        Language::Es => "No se detectó GPU compatible en este equipo.",
        Language::En => "No supported GPU detected on this machine.",
    }
}

pub fn lbl_gpu_clocks(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Frecuencias",
        Language::En => "Clocks",
    }
}

pub fn lbl_gpu_procs(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Procesos usando GPU",
        Language::En => "GPU processes",
    }
}

pub fn lbl_gpu_no_procs(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Ningún proceso activo reportado por el driver.",
        Language::En => "No active processes reported by the driver.",
    }
}

pub fn lbl_net_throughput(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Tráfico en vivo",
        Language::En => "Live throughput",
    }
}

pub fn lbl_net_sockets(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Sockets activos (proceso → IP:puerto)",
        Language::En => "Active sockets (process → IP:port)",
    }
}

pub fn lbl_net_no_ss(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Herramienta `ss` no encontrada en este sistema.",
        Language::En => "`ss` utility not found on this system.",
    }
}

pub fn lbl_net_no_sockets(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Sin conexiones activas en este momento.",
        Language::En => "No active connections right now.",
    }
}

pub fn lbl_physical_disks(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Discos físicos y particiones",
        Language::En => "Physical disks & partitions",
    }
}

pub fn lbl_bat_health(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Salud de la celda",
        Language::En => "Cell health",
    }
}

pub fn lbl_bat_cycles(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Ciclos",
        Language::En => "Cycles",
    }
}

pub fn lbl_bat_none(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Equipo de escritorio (sin batería detectada).",
        Language::En => "Desktop system (no battery detected).",
    }
}

pub fn lbl_power_profile(lang: Language) -> &'static str {
    match lang {
        Language::Es => "Perfil de energía",
        Language::En => "Power profile",
    }
}

pub fn power_profile_label(lang: Language, profile: crate::system::PowerProfile) -> &'static str {
    match (lang, profile) {
        (Language::Es, crate::system::PowerProfile::Battery) => "Ahorro",
        (Language::Es, crate::system::PowerProfile::Balanced) => "Balanceado",
        (Language::Es, crate::system::PowerProfile::Performance) => "Rendimiento",
        (Language::En, crate::system::PowerProfile::Battery) => "Battery",
        (Language::En, crate::system::PowerProfile::Balanced) => "Balanced",
        (Language::En, crate::system::PowerProfile::Performance) => "Performance",
    }
}
