use crate::composure::Composure;
use std::fs;
use std::process::Command;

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

pub fn read_disk_sectors() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/diskstats").ok()?;
    let mut read_sectors = 0u64;
    let mut write_sectors = 0u64;

    for line in content.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let dev = cols[2];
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

/// Lee el espacio usado/total de `/home` (con fallback automático a `/`).
pub fn read_storage_home() -> (f32, f32, f32) {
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

pub fn sample_disk_detail(composure: &Composure) -> DiskDetail {
    DiskDetail {
        disks: read_physical_disks(composure.has_lsblk),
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

fn read_block_temp_c(dev: &str) -> Option<f32> {
    let dev_dir = format!("/sys/block/{dev}/device");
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
