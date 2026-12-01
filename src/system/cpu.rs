use std::fs;
use std::process::Command;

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

pub fn read_cpu_ticks() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let first = content.lines().next()?;
    parse_cpu_line(first)
}

pub fn read_per_core_ticks() -> Vec<(u64, u64)> {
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

pub fn read_uptime_secs() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

pub fn read_max_temp_c() -> Option<f32> {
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

pub fn read_top_cpu_procs(limit: usize) -> Vec<CpuProc> {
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
