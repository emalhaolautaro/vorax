use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBackend {
    Nvidia,
    AmdDrm,
    IntelDrm,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfileBackend {
    System76Power,
    PowerProfilesCtl,
    None,
}

/// Mapa de capacidades del hardware y herramientas disponibles en esta máquina.
/// Se sondea UNA sola vez al arrancar VØRAX para evitar consultar sensores inexistentes
/// o mostrar métricas vacías en equipos que no las tienen.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Composure {
    pub cpu_threads: usize,
    pub has_cpu_temp: bool,
    pub has_swap: bool,
    pub gpu_backend: GpuBackend,
    pub has_ss: bool,
    pub has_lsblk: bool,
    pub has_nvme_temp: bool,
    pub battery_path: Option<PathBuf>,
    pub has_battery_health: bool,
    pub has_battery_cycles: bool,
    pub power_profiles: PowerProfileBackend,
}

impl Composure {
    /// Sondea el sistema una sola vez al inicio.
    pub fn detect() -> Self {
        let cpu_threads = count_cpu_threads();
        let has_cpu_temp = has_any_temp_sensor();
        let has_swap = detect_swap();
        let gpu_backend = detect_gpu_backend();
        let has_ss = command_exists("ss");
        let has_lsblk = command_exists("lsblk");
        let has_nvme_temp = detect_nvme_hwmon();

        let battery_path = find_battery_path();
        let (has_battery_health, has_battery_cycles) = match &battery_path {
            Some(dir) => (
                (dir.join("energy_full").exists() && dir.join("energy_full_design").exists())
                    || (dir.join("charge_full").exists()
                        && dir.join("charge_full_design").exists()),
                dir.join("cycle_count").exists(),
            ),
            None => (false, false),
        };

        let power_profiles = if command_exists("system76-power") {
            PowerProfileBackend::System76Power
        } else if command_exists("powerprofilesctl") {
            PowerProfileBackend::PowerProfilesCtl
        } else {
            PowerProfileBackend::None
        };

        Self {
            cpu_threads,
            has_cpu_temp,
            has_swap,
            gpu_backend,
            has_ss,
            has_lsblk,
            has_nvme_temp,
            battery_path,
            has_battery_health,
            has_battery_cycles,
            power_profiles,
        }
    }

    #[allow(dead_code)]
    pub fn has_gpu(&self) -> bool {
        self.gpu_backend != GpuBackend::None
    }

    #[allow(dead_code)]
    pub fn has_battery(&self) -> bool {
        self.battery_path.is_some()
    }
}

fn count_cpu_threads() -> usize {
    fs::read_to_string("/proc/stat")
        .map(|content| {
            content
                .lines()
                .filter(|line| {
                    line.starts_with("cpu")
                        && line
                            .as_bytes()
                            .get(3)
                            .is_some_and(|b| b.is_ascii_digit())
                })
                .count()
        })
        .unwrap_or(1)
        .max(1)
}

fn has_any_temp_sensor() -> bool {
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            if let Ok(files) = fs::read_dir(entry.path()) {
                for f in files.flatten() {
                    let name = f.file_name();
                    let name = name.to_string_lossy();
                    if name.starts_with("temp") && name.ends_with("_input") {
                        return true;
                    }
                }
            }
        }
    }
    Path::new("/sys/class/thermal/thermal_zone0/temp").exists()
}

fn detect_swap() -> bool {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|content| {
            content
                .lines()
                .find(|l| l.starts_with("SwapTotal:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        })
        .is_some_and(|kb| kb > 0)
}

fn detect_gpu_backend() -> GpuBackend {
    if command_exists("nvidia-smi") {
        return GpuBackend::Nvidia;
    }
    let mut found_intel = false;
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let dev = entry.path().join("device");
            if dev.join("gpu_busy_percent").exists() {
                return GpuBackend::AmdDrm;
            }
            if let Ok(vendor) = fs::read_to_string(dev.join("vendor"))
                && vendor.trim().eq_ignore_ascii_case("0x8086")
            {
                found_intel = true;
            }
        }
    }
    if found_intel {
        GpuBackend::IntelDrm
    } else {
        GpuBackend::None
    }
}

fn detect_nvme_hwmon() -> bool {
    let Ok(entries) = fs::read_dir("/sys/class/hwmon") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = fs::read_to_string(entry.path().join("name")).unwrap_or_default();
        if name.trim().eq_ignore_ascii_case("nvme") {
            return true;
        }
    }
    false
}

fn find_battery_path() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with("BAT") {
            let p = entry.path();
            if p.join("capacity").exists() {
                return Some(p);
            }
        }
    }
    None
}

/// Busca un ejecutable en `$PATH` sin spawnear ningún subproceso.
fn command_exists(bin: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file())
}
