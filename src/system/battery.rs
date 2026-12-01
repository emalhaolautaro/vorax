use crate::composure::{Composure, PowerProfileBackend};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Perfil de energía del sistema (soportado por `system76-power` y `powerprofilesctl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfile {
    Battery,
    Balanced,
    Performance,
}

impl PowerProfile {
    pub const ALL: [Self; 3] = [Self::Battery, Self::Balanced, Self::Performance];
}

/// Datos bajo demanda de la vista expandida de Battery / Energy.
#[derive(Debug, Clone, Default)]
pub struct BatteryDetail {
    pub status: String,
    pub health_percent: Option<f32>,
    pub cycle_count: Option<u32>,
    pub voltage_v: Option<f32>,
    pub active_profile: Option<PowerProfile>,
}

pub fn read_battery() -> (Option<u8>, bool, Option<f32>) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return (None, false, None);
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with("BAT") {
            let dir = entry.path();
            let cap = fs::read_to_string(dir.join("capacity"))
                .ok()
                .and_then(|s| s.trim().parse::<u8>().ok());
            let status = fs::read_to_string(dir.join("status")).unwrap_or_default();
            let charging = matches!(status.trim(), "Charging" | "Full" | "Not charging");

            let watts = fs::read_to_string(dir.join("power_now"))
                .ok()
                .and_then(|s| s.trim().parse::<f64>().ok())
                .map(|uw| (uw.abs() / 1_000_000.0) as f32)
                .or_else(|| {
                    let v = read_f64(&dir.join("voltage_now"))?;
                    let a = read_f64(&dir.join("current_now"))?;
                    Some(((v * a.abs()) / 1_000_000_000_000.0) as f32)
                });

            if cap.is_some() {
                return (cap, charging, watts);
            }
        }
    }
    (None, false, None)
}

pub fn sample_battery_detail(composure: &Composure) -> BatteryDetail {
    let mut detail = BatteryDetail::default();

    if let Some(dir) = &composure.battery_path {
        detail.status = fs::read_to_string(dir.join("status"))
            .unwrap_or_default()
            .trim()
            .to_string();

        let full = read_f64(&dir.join("energy_full")).or_else(|| read_f64(&dir.join("charge_full")));
        let design = read_f64(&dir.join("energy_full_design"))
            .or_else(|| read_f64(&dir.join("charge_full_design")));
        if let (Some(f), Some(d)) = (full, design)
            && d > 0.0
        {
            detail.health_percent = Some(((f / d) * 100.0).clamp(0.0, 100.0) as f32);
        }

        detail.cycle_count = fs::read_to_string(dir.join("cycle_count"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|&c| c > 0);

        detail.voltage_v = read_f64(&dir.join("voltage_now")).map(|uv| (uv / 1_000_000.0) as f32);
    }

    detail.active_profile = read_power_profile(composure.power_profiles);
    detail
}

fn read_f64(path: &Path) -> Option<f64> {
    fs::read_to_string(path).ok()?.trim().parse::<f64>().ok()
}

fn read_power_profile(backend: PowerProfileBackend) -> Option<PowerProfile> {
    match backend {
        PowerProfileBackend::System76Power => {
            let out = Command::new("system76-power").arg("profile").output().ok()?;
            if !out.status.success() {
                return None;
            }
            let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if text.contains("battery") {
                Some(PowerProfile::Battery)
            } else if text.contains("performance") {
                Some(PowerProfile::Performance)
            } else if text.contains("balanced") {
                Some(PowerProfile::Balanced)
            } else {
                None
            }
        }
        PowerProfileBackend::PowerProfilesCtl => {
            let out = Command::new("powerprofilesctl").arg("get").output().ok()?;
            if !out.status.success() {
                return None;
            }
            match String::from_utf8_lossy(&out.stdout).trim() {
                "power-saver" => Some(PowerProfile::Battery),
                "balanced" => Some(PowerProfile::Balanced),
                "performance" => Some(PowerProfile::Performance),
                _ => None,
            }
        }
        PowerProfileBackend::None => None,
    }
}

/// Aplica el perfil de energía seleccionado usando el backend detectado por `Composure`.
pub fn set_power_profile(backend: PowerProfileBackend, profile: PowerProfile) {
    match backend {
        PowerProfileBackend::System76Power => {
            let arg = match profile {
                PowerProfile::Battery => "battery",
                PowerProfile::Balanced => "balanced",
                PowerProfile::Performance => "performance",
            };
            let _ = Command::new("system76-power")
                .args(["profile", arg])
                .output();
        }
        PowerProfileBackend::PowerProfilesCtl => {
            let arg = match profile {
                PowerProfile::Battery => "power-saver",
                PowerProfile::Balanced => "balanced",
                PowerProfile::Performance => "performance",
            };
            let _ = Command::new("powerprofilesctl")
                .args(["set", arg])
                .output();
        }
        PowerProfileBackend::None => {}
    }
}
