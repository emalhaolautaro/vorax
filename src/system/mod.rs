pub mod battery;
pub mod cpu;
pub mod disk;
pub mod gpu;
pub mod memory;
pub mod network;

pub use battery::{BatteryDetail, PowerProfile, set_power_profile};
pub use cpu::CpuDetail;
pub use disk::DiskDetail;
pub use gpu::GpuDetail;
pub use memory::RamDetail;
pub use network::NetDetail;

use crate::composure::Composure;
use crate::config::MetricsConfig;
use std::collections::VecDeque;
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

/// Orquesta lecturas periódicas y deltas (CPU %, Disk MB/s, Net MB/s) delegando en cada submódulo.
#[derive(Debug)]
pub struct SystemMonitor {
    prev_cpu: Option<(u64, u64)>,
    prev_cores: Vec<(u64, u64)>,
    prev_disk: Option<(u64, u64)>,
    prev_net: Option<(u64, u64)>,
    prev_time: Instant,
    disk_history: VecDeque<f32>,
    net_history: VecDeque<f32>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            prev_cpu: cpu::read_cpu_ticks(),
            prev_cores: Vec::new(),
            prev_disk: disk::read_disk_sectors(),
            prev_net: network::read_net_bytes(),
            prev_time: Instant::now(),
            disk_history: VecDeque::from(vec![0.0; HISTORY_LEN]),
            net_history: VecDeque::from(vec![0.0; HISTORY_LEN]),
        }
    }

    pub fn reset_cpu_detail(&mut self) {
        self.prev_cores.clear();
    }

    pub fn sample_cpu_detail(&mut self) -> CpuDetail {
        let current = cpu::read_per_core_ticks();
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

        CpuDetail {
            per_core,
            top_procs: cpu::read_top_cpu_procs(5),
        }
    }

    pub fn sample_ram_detail(&self) -> RamDetail {
        memory::sample_ram_detail()
    }

    pub fn sample_gpu_detail(&self, composure: &Composure) -> GpuDetail {
        gpu::sample_gpu_detail(composure)
    }

    pub fn sample_net_detail(&self, composure: &Composure) -> NetDetail {
        network::sample_net_detail(composure)
    }

    pub fn sample_disk_detail(&self, composure: &Composure) -> DiskDetail {
        disk::sample_disk_detail(composure)
    }

    pub fn sample_battery_detail(&self, composure: &Composure) -> BatteryDetail {
        battery::sample_battery_detail(composure)
    }

    /// Toma una lectura del sistema respetando qué métricas están activas en `MetricsConfig`.
    pub fn sample(&mut self, popup_open: bool, metrics: &MetricsConfig) -> SystemStats {
        let now = Instant::now();
        let dt_secs = now.duration_since(self.prev_time).as_secs_f32().max(0.2);
        self.prev_time = now;

        let cpu_percent = self.sample_cpu();
        let (ram_percent, ram_used_gb, ram_total_gb, swap_used_gb, swap_total_gb) =
            memory::read_meminfo();
        let temp_celsius = cpu::read_max_temp_c();
        let uptime_secs = cpu::read_uptime_secs();
        let (battery_percent, battery_charging, battery_watts) = if metrics.battery || !popup_open {
            battery::read_battery()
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
                gpu::read_gpu_stats()
            } else {
                (None, None, None, None)
            };

        let (storage_used_gb, storage_total_gb, storage_percent) = if popup_open && metrics.disk {
            disk::read_storage_home()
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
        let Some((total, idle)) = cpu::read_cpu_ticks() else {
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
        let Some((r, w)) = disk::read_disk_sectors() else {
            return (0.0, 0.0);
        };
        let res = if let Some((pr, pw)) = self.prev_disk {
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
        let Some((rx, tx)) = network::read_net_bytes() else {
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
