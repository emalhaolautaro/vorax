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
