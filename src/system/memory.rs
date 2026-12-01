use std::fs;
use std::process::Command;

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

pub fn read_meminfo() -> (f32, f32, f32, f32, f32) {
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

pub fn sample_ram_detail() -> RamDetail {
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
