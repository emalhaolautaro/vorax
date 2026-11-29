use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Es,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TempUnit {
    Celsius,
    Fahrenheit,
}

impl TempUnit {
    pub fn format(self, celsius: f32) -> String {
        match self {
            TempUnit::Celsius => format!("{celsius:.0}°C"),
            TempUnit::Fahrenheit => format!("{:.0}°F", celsius * 9.0 / 5.0 + 32.0),
        }
    }
}

/// Preferencias visuales de idioma y unidades.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplayConfig {
    pub language: Language,
    pub temp_unit: TempUnit,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            language: Language::Es,
            temp_unit: TempUnit::Celsius,
        }
    }
}
