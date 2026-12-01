use crate::composure::Composure;
use std::fs;
use std::process::Command;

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

pub fn read_net_bytes() -> Option<(u64, u64)> {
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

pub fn sample_net_detail(composure: &Composure) -> NetDetail {
    if !composure.has_ss {
        return NetDetail::default();
    }
    NetDetail {
        sockets: read_active_sockets(14),
    }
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
