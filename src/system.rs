use crate::composure::{Composure, GpuBackend, PowerProfileBackend};
use crate::config::MetricsConfig;
use std::collections::VecDeque;
use std::fs;
use std::process::Command;
use std::time::Instant;

const HISTORY_LEN: usize = 24;

/// Snapshot liviano de métricas del sistema leídas directo de `/proc` y `/sys` (+ GPU).
#[derive(Debug, Clone, Default)]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub swap_used_gb: f32,
    pub swap_total_gb: f32,
    pub storage_used_gb: f32,
    pub storage_total_gb: f32,
    pub storage_percent: f32,
    pub temp_celsius: Option<f32>,
    pub gpu_percent: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub disk_read_mbs: f32,
    pub disk_write_mbs: f32,
    pub net_rx_mbs: f32,
    pub net_tx_mbs: f32,
    pub disk_history: Vec<f32>,
    pub net_history: Vec<f32>,
    pub uptime_secs: u64,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub battery_watts: Option<f32>,
}

/// Proceso con mayor consumo de CPU (para la vista expandida de CPU).
#[derive(Debug, Clone)]
pub struct CpuProc {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
}

/// Datos bajo demanda de la vista expandida de CPU (solo se consulta mientras está abierta).
#[derive(Debug, Clone, Default)]
pub struct CpuDetail {
    pub per_core: Vec<f32>,
    pub top_procs: Vec<CpuProc>,
}

/// Proceso con mayor consumo de RAM (RSS en MiB).
#[derive(Debug, Clone)]
pub struct RamProc {
    pub pid: u32,
    pub name: String,
    pub rss_mb: f32,
}

/// Datos bajo demanda de la vista expandida de RAM / Swap.
#[derive(Debug, Clone, Default)]
pub struct RamDetail {
    pub total_gb: f32,
    pub active_gb: f32,
    pub cached_gb: f32,
    pub swap_used_gb: f32,
    pub swap_total_gb: f32,
    pub top_procs: Vec<RamProc>,
}

/// Proceso que está usando la GPU.
#[derive(Debug, Clone)]
pub struct GpuProc {
    pub pid: u32,
    pub name: String,
    pub vram_mb: Option<f32>,
}

/// Datos bajo demanda de la vista expandida de GPU / VRAM.
#[derive(Debug, Clone, Default)]
pub struct GpuDetail {
    pub name: String,
    pub util_percent: Option<f32>,
    pub temp_c: Option<f32>,
    pub power_watts: Option<f32>,
    pub power_limit_watts: Option<f32>,
    pub core_clock_mhz: Option<u32>,
    pub mem_clock_mhz: Option<u32>,
    pub vram_used_mb: Option<f32>,
    pub vram_total_mb: Option<f32>,
    pub procs: Vec<GpuProc>,
}

/// Socket de red activo (conexión establecida o puerto escuchando).
#[derive(Debug, Clone)]
pub struct NetSocket {
    pub proto: String,
    pub state: String,
    pub process: String,
    pub endpoint: String,
}

/// Datos bajo demanda de la vista expandida de Network.
#[derive(Debug, Clone, Default)]
pub struct NetDetail {
    pub sockets: Vec<NetSocket>,
}

/// Partición dentro de un disco físico (montada o `[UNMOUNTED]`).
#[derive(Debug, Clone)]
pub struct DiskPartition {
    pub name: String,
    pub size_gb: f32,
    pub mountpoint: Option<String>,
}

/// Disco físico real (`/sys/block` + `lsblk`) con su temperatura NVMe si existe.
#[derive(Debug, Clone)]
pub struct PhysicalDisk {
    pub name: String,
    pub model: String,
    pub size_gb: f32,
    pub temp_c: Option<f32>,
    pub partitions: Vec<DiskPartition>,
}

/// Datos bajo demanda de la vista expandida de Disk / Storage.
#[derive(Debug, Clone, Default)]
pub struct DiskDetail {
    pub disks: Vec<PhysicalDisk>,
}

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

/// Snapshot activo del módulo expandido (solo existe el que estás mirando ahora).
#[derive(Debug, Clone)]
pub enum DetailData {
    Cpu(CpuDetail),
    Ram(RamDetail),
    Gpu(GpuDetail),
    Network(NetDetail),
    Disk(DiskDetail),
    Battery(BatteryDetail),
}

/// Guarda las lecturas anteriores para calcular deltas (CPU %, Disk MB/s, Net MB/s) e historial.
#[derive(Debug)]
pub struct SystemMonitor {
    prev_cpu: Option<(u64, u64)>,
    prev_cores: Vec<(u64, u64)>,
    prev_disk: Option<(u64, u64)>, // (read_sectors, write_sectors)
    prev_net: Option<(u64, u64)>,  // (rx_bytes, tx_bytes)
    prev_time: Instant,
    disk_history: VecDeque<f32>,
    net_history: VecDeque<f32>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            prev_cpu: read_cpu_ticks(),
            prev_cores: Vec::new(),
            prev_disk: read_disk_sectors(),
            prev_net: read_net_bytes(),
            prev_time: Instant::now(),
            disk_history: VecDeque::from(vec![0.0; HISTORY_LEN]),
            net_history: VecDeque::from(vec![0.0; HISTORY_LEN]),
        }
    }

    /// Limpia el estado de deltas por núcleo al salir de la vista detalle de CPU.
    pub fn reset_cpu_detail(&mut self) {
        self.prev_cores.clear();
    }

    /// Consulta bajo demanda: % por cada hilo/núcleo (`/proc/stat`) + Top 5 procesos por CPU.
    pub fn sample_cpu_detail(&mut self) -> CpuDetail {
        let current = read_per_core_ticks();
        let per_core = if self.prev_cores.len() == current.len() {
            current
                .iter()
                .zip(self.prev_cores.iter())
                .map(|(&(tot, idle), &(ptot, pidle))| {
                    let dt = tot.saturating_sub(ptot);
                    let di = idle.saturating_sub(pidle);
                    if dt > 0 {
                        (((dt.saturating_sub(di)) as f32 / dt as f32) * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    }
                })
                .collect()
        } else {
            vec![0.0; current.len()]
        };
        self.prev_cores = current;

        let top_procs = read_top_cpu_procs(5);
        CpuDetail {
            per_core,
            top_procs,
        }
    }

    /// Consulta bajo demanda: desglose Activa / Caché / Swap (`/proc/meminfo`) + Top 5 por RSS.
    pub fn sample_ram_detail(&self) -> RamDetail {
        let mut total_kb = 0u64;
        let mut active_kb = 0u64;
        let mut buffers_kb = 0u64;
        let mut cached_kb = 0u64;
        let mut sreclaim_kb = 0u64;
        let mut swap_total_kb = 0u64;
        let mut swap_free_kb = 0u64;

        if let Ok(content) = fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                let val = || {
                    line.split_whitespace()
                        .nth(1)
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(0)
                };
                if line.starts_with("MemTotal:") {
                    total_kb = val();
                } else if line.starts_with("Active:") {
                    active_kb = val();
                } else if line.starts_with("Buffers:") {
                    buffers_kb = val();
                } else if line.starts_with("Cached:") {
                    cached_kb = val();
                } else if line.starts_with("SReclaimable:") {
                    sreclaim_kb = val();
                } else if line.starts_with("SwapTotal:") {
                    swap_total_kb = val();
                } else if line.starts_with("SwapFree:") {
                    swap_free_kb = val();
                }
            }
        }

        let gib = 1_048_576.0_f32;
        RamDetail {
            total_gb: total_kb as f32 / gib,
            active_gb: active_kb as f32 / gib,
            cached_gb: (buffers_kb + cached_kb + sreclaim_kb) as f32 / gib,
            swap_used_gb: swap_total_kb.saturating_sub(swap_free_kb) as f32 / gib,
            swap_total_gb: swap_total_kb as f32 / gib,
            top_procs: read_top_ram_procs(5),
        }
    }

    /// Consulta bajo demanda de GPU: Watts, frecuencias, VRAM detallada y procesos activos.
    pub fn sample_gpu_detail(&self, composure: &Composure) -> GpuDetail {
        match composure.gpu_backend {
            GpuBackend::Nvidia => read_nvidia_detail(),
            GpuBackend::AmdDrm => read_amd_detail(),
            GpuBackend::IntelDrm => read_intel_detail(),
            GpuBackend::None => GpuDetail::default(),
        }
    }

    /// Consulta bajo demanda de Network: sockets activos (`ss -tunapH`) ordenados de forma estable.
    pub fn sample_net_detail(&self, composure: &Composure) -> NetDetail {
        if !composure.has_ss {
            return NetDetail::default();
        }
        NetDetail {
            sockets: read_active_sockets(14),
        }
    }

    /// Consulta bajo demanda de Disk / Storage: discos físicos (montados y `[UNMOUNTED]`) + temp NVMe.
    pub fn sample_disk_detail(&self, composure: &Composure) -> DiskDetail {
        DiskDetail {
            disks: read_physical_disks(composure.has_lsblk),
        }
    }

    /// Consulta bajo demanda de Battery: salud de celda, ciclos, voltaje y perfil de energía activo.
    pub fn sample_battery_detail(&self, composure: &Composure) -> BatteryDetail {
        read_battery_detail(composure)
    }

    /// Toma una lectura del sistema respetando qué métricas están activas en `MetricsConfig`.
    /// Si una métrica está apagada (o el popup está cerrado para GPU/Storage), ni siquiera la consulta.
    pub fn sample(&mut self, popup_open: bool, metrics: &MetricsConfig) -> SystemStats {
        let now = Instant::now();
        let dt_secs = now.duration_since(self.prev_time).as_secs_f32().max(0.2);
        self.prev_time = now;

        // CPU, RAM, Temp, Uptime y Batería alimentan también los estados del personaje
        let cpu_percent = self.sample_cpu();
        let (ram_percent, ram_used_gb, ram_total_gb, swap_used_gb, swap_total_gb) = read_meminfo();
        let temp_celsius = read_max_temp_c();
        let uptime_secs = read_uptime_secs();
        let (battery_percent, battery_charging, battery_watts) = if metrics.battery || !popup_open {
            read_battery()
        } else {
            (None, false, None)
        };

        let (disk_read_mbs, disk_write_mbs) = if metrics.disk {
            let pair = self.sample_disk(dt_secs);
            push_history(&mut self.disk_history, pair.0 + pair.1);
            pair
        } else {
            (0.0, 0.0)
        };

        let (net_rx_mbs, net_tx_mbs) = if metrics.network {
            let pair = self.sample_net(dt_secs);
            push_history(&mut self.net_history, pair.0 + pair.1);
            pair
        } else {
            (0.0, 0.0)
        };

        let (gpu_percent, gpu_temp_c, vram_used_gb, vram_total_gb) =
            if popup_open && metrics.needs_gpu_query() {
                read_gpu_stats()
            } else {
                (None, None, None, None)
            };

        let (storage_used_gb, storage_total_gb, storage_percent) =
            if popup_open && metrics.disk {
                read_storage_home()
            } else {
                (0.0, 0.0, 0.0)
            };

        SystemStats {
            cpu_percent,
            ram_percent,
            ram_used_gb,
            ram_total_gb,
            swap_used_gb,
            swap_total_gb,
            storage_used_gb,
            storage_total_gb,
            storage_percent,
            temp_celsius,
            gpu_percent,
            gpu_temp_c,
            vram_used_gb,
            vram_total_gb,
            disk_read_mbs,
            disk_write_mbs,
            net_rx_mbs,
            net_tx_mbs,
            disk_history: self.disk_history.iter().copied().collect(),
            net_history: self.net_history.iter().copied().collect(),
            uptime_secs,
            battery_percent,
            battery_charging,
            battery_watts,
        }
    }

    fn sample_cpu(&mut self) -> f32 {
        let Some((total, idle)) = read_cpu_ticks() else {
            return 0.0;
        };
        let pct = if let Some((prev_total, prev_idle)) = self.prev_cpu {
            let dt = total.saturating_sub(prev_total);
            let di = idle.saturating_sub(prev_idle);
            if dt > 0 {
                ((dt.saturating_sub(di)) as f32 / dt as f32) * 100.0
            } else {
                0.0
            }
        } else {
            0.0
        };
        self.prev_cpu = Some((total, idle));
        pct.clamp(0.0, 100.0)
    }

    fn sample_disk(&mut self, dt_secs: f32) -> (f32, f32) {
        let Some((r, w)) = read_disk_sectors() else {
            return (0.0, 0.0);
        };
        let res = if let Some((pr, pw)) = self.prev_disk {
            // Cada sector en /proc/diskstats son 512 bytes
            let read_mbs = (r.saturating_sub(pr) as f32 * 512.0) / (1_048_576.0 * dt_secs);
            let write_mbs = (w.saturating_sub(pw) as f32 * 512.0) / (1_048_576.0 * dt_secs);
            (read_mbs.max(0.0), write_mbs.max(0.0))
        } else {
            (0.0, 0.0)
        };
        self.prev_disk = Some((r, w));
        res
    }

    fn sample_net(&mut self, dt_secs: f32) -> (f32, f32) {
        let Some((rx, tx)) = read_net_bytes() else {
            return (0.0, 0.0);
        };
        let res = if let Some((prx, ptx)) = self.prev_net {
            let rx_mbs = (rx.saturating_sub(prx) as f32) / (1_048_576.0 * dt_secs);
            let tx_mbs = (tx.saturating_sub(ptx) as f32) / (1_048_576.0 * dt_secs);
            (rx_mbs.max(0.0), tx_mbs.max(0.0))
        } else {
            (0.0, 0.0)
        };
        self.prev_net = Some((rx, tx));
        res
    }
}

fn push_history(buf: &mut VecDeque<f32>, value: f32) {
    if buf.len() >= HISTORY_LEN {
        buf.pop_front();
    }
    buf.push_back(value);
}

pub fn format_uptime(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    format!("{h}h {m:02}m")
}

pub fn format_rate(mbs: f32) -> String {
    if mbs >= 10.0 {
        format!("{mbs:.0} MB/s")
    } else if mbs >= 0.1 {
        format!("{mbs:.1} MB/s")
    } else {
        let kbs = mbs * 1024.0;
        format!("{kbs:.0} KB/s")
    }
}

// ── Lectura directa de /proc y /sys ──────────────────────────────────────────

fn read_cpu_ticks() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let first = content.lines().next()?;
    parse_cpu_line(first)
}

fn read_per_core_ticks() -> Vec<(u64, u64)> {
    let Ok(content) = fs::read_to_string("/proc/stat") else {
        return Vec::new();
    };
    content
        .lines()
        .skip(1)
        .take_while(|line| {
            line.starts_with("cpu")
                && line
                    .as_bytes()
                    .get(3)
                    .is_some_and(|b| b.is_ascii_digit())
        })
        .filter_map(parse_cpu_line)
        .collect()
}

fn parse_cpu_line(line: &str) -> Option<(u64, u64)> {
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    if nums.len() < 4 {
        return None;
    }
    let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
    let total: u64 = nums.iter().sum();
    Some((total, idle))
}

fn read_top_cpu_procs(limit: usize) -> Vec<CpuProc> {
    let Ok(output) = Command::new("ps")
        .args(["-eo", "pid=,pcpu=,comm=", "--sort=-pcpu"])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut list = Vec::with_capacity(limit);
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(pid_s) = parts.next() else { continue };
        let Some(cpu_s) = parts.next() else { continue };
        let rest: Vec<&str> = parts.collect();
        if rest.is_empty() {
            continue;
        }
        let Ok(pid) = pid_s.parse::<u32>() else { continue };
        let Ok(cpu_percent) = cpu_s.parse::<f32>() else { continue };
        let name = rest.join(" ");
        if name == "ps" {
            continue;
        }
        list.push(CpuProc {
            pid,
            name,
            cpu_percent,
        });
        if list.len() >= limit {
            break;
        }
    }
    list
}

fn read_top_ram_procs(limit: usize) -> Vec<RamProc> {
    let Ok(output) = Command::new("ps")
        .args(["-eo", "pid=,rss=,comm=", "--sort=-rss"])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut list = Vec::with_capacity(limit);
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(pid_s) = parts.next() else { continue };
        let Some(rss_s) = parts.next() else { continue };
        let rest: Vec<&str> = parts.collect();
        if rest.is_empty() {
            continue;
        }
        let Ok(pid) = pid_s.parse::<u32>() else { continue };
        let Ok(rss_kb) = rss_s.parse::<f32>() else { continue };
        let name = rest.join(" ");
        if name == "ps" {
            continue;
        }
        list.push(RamProc {
            pid,
            name,
            rss_mb: rss_kb / 1024.0,
        });
        if list.len() >= limit {
            break;
        }
    }
    list
}

fn read_meminfo() -> (f32, f32, f32, f32, f32) {
    let Ok(content) = fs::read_to_string("/proc/meminfo") else {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    };
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;
    let mut swap_total_kb = 0u64;
    let mut swap_free_kb = 0u64;

    for line in content.lines() {
        let val = || {
            line.split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0)
        };
        if line.starts_with("MemTotal:") {
            total_kb = val();
        } else if line.starts_with("MemAvailable:") {
            avail_kb = val();
        } else if line.starts_with("SwapTotal:") {
            swap_total_kb = val();
        } else if line.starts_with("SwapFree:") {
            swap_free_kb = val();
        }
    }

    let (pct, used_gb, total_gb) = if total_kb > 0 {
        let used_kb = total_kb.saturating_sub(avail_kb);
        (
            (used_kb as f32 / total_kb as f32) * 100.0,
            used_kb as f32 / 1_048_576.0,
            total_kb as f32 / 1_048_576.0,
        )
    } else {
        (0.0, 0.0, 0.0)
    };

    let swap_used_gb = swap_total_kb.saturating_sub(swap_free_kb) as f32 / 1_048_576.0;
    let swap_total_gb = swap_total_kb as f32 / 1_048_576.0;
    (pct, used_gb, total_gb, swap_used_gb, swap_total_gb)
}

fn read_uptime_secs() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

fn read_max_temp_c() -> Option<f32> {
    // 1. Prioriza drivers reales de CPU (Intel coretemp, AMD k10temp/zenpower, ARM cpu_thermal)
    //    para evitar sensores ACPI genéricos (`acpitz`) que suelen quedar clavados en un valor fijo.
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        let mut cpu_package: Option<f32> = None;
        let mut cpu_max: Option<f32> = None;
        let mut fallback_non_acpi: Option<f32> = None;

        for entry in entries.flatten() {
            let dir = entry.path();
            let driver = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .trim()
                .to_lowercase();

            let is_cpu_driver = matches!(
                driver.as_str(),
                "coretemp" | "k10temp" | "zenpower" | "cpu_thermal" | "soc_thermal"
            );
            let is_acpi = driver == "acpitz";

            if let Ok(files) = fs::read_dir(&dir) {
                for f in files.flatten() {
                    let name = f.file_name();
                    let name = name.to_string_lossy();
                    if !(name.starts_with("temp") && name.ends_with("_input")) {
                        continue;
                    }
                    let Ok(raw) = fs::read_to_string(f.path()) else {
                        continue;
                    };
                    let Ok(milli) = raw.trim().parse::<f32>() else {
                        continue;
                    };
                    let c = milli / 1000.0;
                    if !(10.0..125.0).contains(&c) {
                        continue;
                    }

                    if is_cpu_driver {
                        let label_path = dir.join(name.replace("_input", "_label"));
                        let label = fs::read_to_string(label_path)
                            .unwrap_or_default()
                            .trim()
                            .to_lowercase();
                        if label.contains("package") || label == "tctl" || label == "tdie" {
                            cpu_package = Some(cpu_package.map_or(c, |m| m.max(c)));
                        }
                        cpu_max = Some(cpu_max.map_or(c, |m| m.max(c)));
                    } else if !is_acpi {
                        fallback_non_acpi = Some(fallback_non_acpi.map_or(c, |m| m.max(c)));
                    }
                }
            }
        }

        if let Some(t) = cpu_package.or(cpu_max).or(fallback_non_acpi) {
            return Some(t);
        }
    }

    // 2. Último fallback: thermal_zone*
    let mut max_temp: Option<f32> = None;
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with("thermal_zone")
                && let Ok(raw) = fs::read_to_string(entry.path().join("temp"))
                && let Ok(milli) = raw.trim().parse::<f32>()
            {
                let c = milli / 1000.0;
                if (10.0..125.0).contains(&c) {
                    max_temp = Some(max_temp.map_or(c, |m| m.max(c)));
                }
            }
        }
    }

    max_temp
}

fn read_battery() -> (Option<u8>, bool, Option<f32>) {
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

            // Potencia en Watts: intenta `power_now` (µW) o `voltage_now` (µV) * `current_now` (µA)
            let watts = fs::read_to_string(dir.join("power_now"))
                .ok()
                .and_then(|s| s.trim().parse::<f64>().ok())
                .map(|uw| (uw.abs() / 1_000_000.0) as f32)
                .or_else(|| {
                    let v = fs::read_to_string(dir.join("voltage_now"))
                        .ok()?
                        .trim()
                        .parse::<f64>()
                        .ok()?;
                    let a = fs::read_to_string(dir.join("current_now"))
                        .ok()?
                        .trim()
                        .parse::<f64>()
                        .ok()?;
                    Some(((v * a.abs()) / 1_000_000_000_000.0) as f32)
                });

            if cap.is_some() {
                return (cap, charging, watts);
            }
        }
    }
    (None, false, None)
}

/// Lee el espacio usado/total de `/home` (con fallback automático a `/`).
fn read_storage_home() -> (f32, f32, f32) {
    let target = if std::path::Path::new("/home").exists() {
        "/home"
    } else {
        "/"
    };
    let Ok(output) = Command::new("df").args(["-B1", target]).output() else {
        return (0.0, 0.0, 0.0);
    };
    if !output.status.success() {
        return (0.0, 0.0, 0.0);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(line) = text.lines().nth(1) else {
        return (0.0, 0.0, 0.0);
    };
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 4 {
        return (0.0, 0.0, 0.0);
    }
    let total_b = cols[1].parse::<f64>().unwrap_or(0.0);
    let used_b = cols[2].parse::<f64>().unwrap_or(0.0);
    if total_b <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let gib = 1_073_741_824.0;
    (
        (used_b / gib) as f32,
        (total_b / gib) as f32,
        ((used_b / total_b) * 100.0) as f32,
    )
}

fn read_disk_sectors() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/diskstats").ok()?;
    let mut read_sectors = 0u64;
    let mut write_sectors = 0u64;

    for line in content.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let dev = cols[2];
        // Solo discos físicos principales (nvme0n1, sda, vda), ignorando particiones (sda1, nvme0n1p1)
        let is_whole_disk = (dev.starts_with("nvme") && !dev.contains('p'))
            || ((dev.starts_with("sd") || dev.starts_with("vd"))
                && !dev.chars().last().is_some_and(|c| c.is_ascii_digit()));
        if !is_whole_disk {
            continue;
        }
        read_sectors = read_sectors.saturating_add(cols[5].parse::<u64>().unwrap_or(0));
        write_sectors = write_sectors.saturating_add(cols[9].parse::<u64>().unwrap_or(0));
    }

    Some((read_sectors, write_sectors))
}

fn read_net_bytes() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/net/dev").ok()?;
    let mut rx = 0u64;
    let mut tx = 0u64;

    for line in content.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        if iface.trim() == "lo" {
            continue;
        }
        let cols: Vec<&str> = rest.split_whitespace().collect();
        if cols.len() >= 9 {
            rx = rx.saturating_add(cols[0].parse::<u64>().unwrap_or(0));
            tx = tx.saturating_add(cols[8].parse::<u64>().unwrap_or(0));
        }
    }

    Some((rx, tx))
}

/// Lee GPU %, Temp y VRAM: intenta NVIDIA (`nvidia-smi`) y si no, AMD (`/sys/class/drm`).
fn read_gpu_stats() -> (Option<f32>, Option<f32>, Option<f32>, Option<f32>) {
    if let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu,temperature.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && output.status.success()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(first) = text.lines().next() {
            let parts: Vec<f32> = first
                .split(',')
                .filter_map(|p| p.trim().parse::<f32>().ok())
                .collect();
            if parts.len() == 4 {
                return (
                    Some(parts[0].clamp(0.0, 100.0)),
                    Some(parts[1]),
                    Some(parts[2] / 1024.0),
                    Some(parts[3] / 1024.0),
                );
            }
        }
    }

    // Fallback AMD / DRM sysfs
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let dev = entry.path().join("device");
            let busy = fs::read_to_string(dev.join("gpu_busy_percent"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok());
            if let Some(util) = busy {
                let vram_used = fs::read_to_string(dev.join("mem_info_vram_used"))
                    .ok()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|b| (b / 1_073_741_824.0) as f32);
                let vram_total = fs::read_to_string(dev.join("mem_info_vram_total"))
                    .ok()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|b| (b / 1_073_741_824.0) as f32);
                return (Some(util), None, vram_used, vram_total);
            }
        }
    }

    (None, None, None, None)
}

fn read_nvidia_detail() -> GpuDetail {
    let mut detail = GpuDetail::default();

    if let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,temperature.gpu,power.draw,power.limit,clocks.gr,clocks.mem,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && output.status.success()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(first) = text.lines().next() {
            let cols: Vec<&str> = first.split(',').map(|s| s.trim()).collect();
            if cols.len() >= 9 {
                detail.name = cols[0].to_string();
                detail.util_percent = cols[1].parse::<f32>().ok();
                detail.temp_c = cols[2].parse::<f32>().ok();
                detail.power_watts = cols[3].parse::<f32>().ok();
                detail.power_limit_watts = cols[4].parse::<f32>().ok();
                detail.core_clock_mhz = cols[5].parse::<u32>().ok();
                detail.mem_clock_mhz = cols[6].parse::<u32>().ok();
                detail.vram_used_mb = cols[7].parse::<f32>().ok();
                detail.vram_total_mb = cols[8].parse::<f32>().ok();
            }
        }
    }

    // Procesos usando GPU: primero compute-apps (con VRAM exacta), fallback a pmon
    if let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-compute-apps=pid,process_name,used_memory",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && output.status.success()
    {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if cols.len() >= 3
                && let Ok(pid) = cols[0].parse::<u32>()
            {
                let short_name = cols[1]
                    .rsplit('/')
                    .next()
                    .unwrap_or(cols[1])
                    .to_string();
                detail.procs.push(GpuProc {
                    pid,
                    name: short_name,
                    vram_mb: cols[2].parse::<f32>().ok(),
                });
            }
        }
    }

    if detail.procs.is_empty()
        && let Ok(output) = Command::new("nvidia-smi").args(["pmon", "-c", "1"]).output()
        && output.status.success()
    {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if line.trim_start().starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 10
                && let Ok(pid) = cols[1].parse::<u32>()
            {
                detail.procs.push(GpuProc {
                    pid,
                    name: cols[9].to_string(),
                    vram_mb: None,
                });
            }
        }
    }

    detail
}

fn read_amd_detail() -> GpuDetail {
    let mut detail = GpuDetail {
        name: "AMD GPU (amdgpu)".to_string(),
        ..Default::default()
    };
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let dev = entry.path().join("device");
            if let Ok(raw) = fs::read_to_string(dev.join("gpu_busy_percent"))
                && let Ok(util) = raw.trim().parse::<f32>()
            {
                detail.util_percent = Some(util);
                detail.vram_used_mb = fs::read_to_string(dev.join("mem_info_vram_used"))
                    .ok()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|b| (b / 1_048_576.0) as f32);
                detail.vram_total_mb = fs::read_to_string(dev.join("mem_info_vram_total"))
                    .ok()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|b| (b / 1_048_576.0) as f32);

                // Busca hwmon dentro del dispositivo amdgpu para temp y watts
                if let Ok(hwmons) = fs::read_dir(dev.join("hwmon")) {
                    for hw in hwmons.flatten() {
                        let p = hw.path();
                        detail.temp_c = fs::read_to_string(p.join("temp1_input"))
                            .ok()
                            .and_then(|s| s.trim().parse::<f32>().ok())
                            .map(|m| m / 1000.0);
                        detail.power_watts = fs::read_to_string(p.join("power1_average"))
                            .ok()
                            .and_then(|s| s.trim().parse::<f64>().ok())
                            .map(|uw| (uw / 1_000_000.0) as f32);
                    }
                }
                break;
            }
        }
    }
    detail
}

fn read_intel_detail() -> GpuDetail {
    let mut detail = GpuDetail {
        name: "Intel GPU (DRM)".to_string(),
        ..Default::default()
    };
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Ok(vendor) = fs::read_to_string(p.join("device/vendor"))
                && vendor.trim().eq_ignore_ascii_case("0x8086")
            {
                detail.core_clock_mhz = fs::read_to_string(p.join("gt_cur_freq_mhz"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok());
                break;
            }
        }
    }
    detail
}

fn read_active_sockets(limit: usize) -> Vec<NetSocket> {
    let Ok(output) = Command::new("ss").args(["-tunapH"]).output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut sockets: Vec<NetSocket> = Vec::new();

    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 6 {
            continue;
        }
        let proto = cols[0].to_uppercase();
        let state = cols[1];
        if !matches!(state, "ESTAB" | "LISTEN") {
            continue;
        }

        let endpoint = if state == "LISTEN" {
            cols[4].to_string()
        } else {
            cols[5].to_string()
        };

        let proc_raw = if cols.len() >= 7 {
            cols[6..].join(" ")
        } else {
            String::new()
        };
        let process = parse_ss_process(&proc_raw).unwrap_or_else(|| "system".to_string());

        // Evita duplicados idénticos (ej. varias conexiones del mismo proceso al mismo endpoint)
        if !sockets
            .iter()
            .any(|s| s.process == process && s.endpoint == endpoint && s.state == state)
        {
            sockets.push(NetSocket {
                proto,
                state: state.to_string(),
                process,
                endpoint,
            });
        }
    }

    // Orden determinista ("lista quieta"): primero sockets con proceso de usuario, luego alfabético
    sockets.sort_by(|a, b| {
        let a_sys = a.process == "system";
        let b_sys = b.process == "system";
        a_sys
            .cmp(&b_sys)
            .then_with(|| a.process.cmp(&b.process))
            .then_with(|| a.endpoint.cmp(&b.endpoint))
    });
    sockets.truncate(limit);
    sockets
}

fn parse_ss_process(users_col: &str) -> Option<String> {
    let start = users_col.find("((\"")? + 3;
    let rest = &users_col[start..];
    let end = rest.find('"')?;
    let name = &rest[..end];
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn read_physical_disks(has_lsblk: bool) -> Vec<PhysicalDisk> {
    if has_lsblk
        && let Ok(output) = Command::new("lsblk")
            .args(["-b", "-o", "NAME,TYPE,SIZE,MOUNTPOINT,MODEL", "-P"])
            .output()
        && output.status.success()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        let mut disks: Vec<PhysicalDisk> = Vec::new();
        let gib = 1_073_741_824.0_f64;

        for line in text.lines() {
            let name = parse_kv(line, "NAME").unwrap_or_default();
            let dtype = parse_kv(line, "TYPE").unwrap_or_default();
            let size_b: f64 = parse_kv(line, "SIZE")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0);
            let mount = parse_kv(line, "MOUNTPOINT").unwrap_or_default();
            let model = parse_kv(line, "MODEL").unwrap_or_default();

            if name.starts_with("loop") || name.starts_with("zram") || name.starts_with("ram") {
                continue;
            }

            if dtype == "disk" {
                let temp_c = read_block_temp_c(&name);
                disks.push(PhysicalDisk {
                    name: name.clone(),
                    model: if model.is_empty() { name } else { model },
                    size_gb: (size_b / gib) as f32,
                    temp_c,
                    partitions: Vec::new(),
                });
            } else if dtype == "part" {
                let mp = if mount.is_empty() { None } else { Some(mount) };
                if let Some(parent) = disks.iter_mut().find(|d| name.starts_with(&d.name)) {
                    parent.partitions.push(DiskPartition {
                        name,
                        size_gb: (size_b / gib) as f32,
                        mountpoint: mp,
                    });
                }
            }
        }
        return disks;
    }

    // Fallback directo desde /sys/block si lsblk no está disponible
    let mut disks = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/block") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("loop") || name.starts_with("zram") || name.starts_with("ram") {
                continue;
            }
            let sectors: u64 = fs::read_to_string(entry.path().join("size"))
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            let model = fs::read_to_string(entry.path().join("device/model"))
                .unwrap_or_default()
                .trim()
                .to_string();
            disks.push(PhysicalDisk {
                name: name.clone(),
                model: if model.is_empty() { name.clone() } else { model },
                size_gb: (sectors as f64 * 512.0 / 1_073_741_824.0) as f32,
                temp_c: read_block_temp_c(&name),
                partitions: Vec::new(),
            });
        }
    }
    disks
}

fn parse_kv(line: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].trim().to_string())
}

/// Lee la temperatura del sensor hwmon asociado a un disco físico (`/sys/block/<dev>/device/hwmon*`).
fn read_block_temp_c(dev: &str) -> Option<f32> {
    let dev_dir = format!("/sys/block/{dev}/device");
    // En NVMe los hwmon pueden estar directo en `device/hwmon*` o en `device/hwmon/hwmon*`
    for candidate in [format!("{dev_dir}/hwmon"), dev_dir] {
        let Ok(entries) = fs::read_dir(&candidate) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("hwmon")
                && let Ok(raw) = fs::read_to_string(p.join("temp1_input"))
                && let Ok(milli) = raw.trim().parse::<f32>()
            {
                let c = milli / 1000.0;
                if (10.0..120.0).contains(&c) {
                    return Some(c);
                }
            }
        }
    }
    None
}

fn read_battery_detail(composure: &Composure) -> BatteryDetail {
    let mut detail = BatteryDetail::default();

    if let Some(dir) = &composure.battery_path {
        detail.status = fs::read_to_string(dir.join("status"))
            .unwrap_or_default()
            .trim()
            .to_string();

        // Salud de la celda: intenta energy_full/design y luego charge_full/design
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

fn read_f64(path: &std::path::Path) -> Option<f64> {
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
