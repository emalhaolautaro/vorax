use crate::composure::{Composure, GpuBackend};
use std::fs;
use std::process::Command;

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

/// Lee GPU %, Temp y VRAM para la tarjeta principal: intenta NVIDIA (`nvidia-smi`) y si no, AMD DRM.
pub fn read_gpu_stats() -> (Option<f32>, Option<f32>, Option<f32>, Option<f32>) {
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

pub fn sample_gpu_detail(composure: &Composure) -> GpuDetail {
    match composure.gpu_backend {
        GpuBackend::Nvidia => read_nvidia_detail(),
        GpuBackend::AmdDrm => read_amd_detail(),
        GpuBackend::IntelDrm => read_intel_detail(),
        GpuBackend::None => GpuDetail::default(),
    }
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
