// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Recolección de métricas del sistema en Linux usando `/proc` y `/sys`.
//!
//! - CPU: `/proc/stat` (deltas de la línea `cpu`).
//! - Memoria: `/proc/meminfo` (`MemTotal` y `MemAvailable`).
//! - GPU: `/sys/class/drm/card*/device/gpu_busy_percent` (driver `amdgpu`;
//!   si el equipo no expone ese contador, la fila de GPU se oculta).
//! - Red: `/proc/net/dev` (deltas de bytes recibidos y enviados; excluye `lo`).
//! - Batería: `/sys/class/power_supply/*` (`type`, `capacity`, `status`).

use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Clone, Copy, Default)]
pub struct Battery {
    pub percent: f32,
    pub charging: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub cpu_pct: f32,
    pub ram_pct: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu_pct: Option<f32>,
    pub net_up: f64,
    pub net_down: f64,
    pub battery: Option<Battery>,
}

pub struct Sampler {
    cpu_prev: Option<(u64, u64)>,
    net_prev: Option<(u64, u64, Instant)>,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            cpu_prev: None,
            net_prev: None,
        }
    }

    pub fn sample(&mut self) -> Sample {
        let mut s = Sample::default();

        // --- CPU ---
        if let Some((total, idle)) = read_cpu_times() {
            if let Some((pt, pi)) = self.cpu_prev {
                let dt = total.saturating_sub(pt);
                let di = idle.saturating_sub(pi);
                s.cpu_pct = if dt > 0 {
                    ((dt.saturating_sub(di)) as f32 * 100.0 / dt as f32).clamp(0.0, 100.0)
                } else {
                    0.0
                };
            }
            self.cpu_prev = Some((total, idle));
        }

        // --- Memoria ---
        if let Some((total_kb, avail_kb)) = read_meminfo() {
            let total = total_kb.saturating_mul(1024);
            let avail = avail_kb.min(total_kb).saturating_mul(1024);
            let used = total.saturating_sub(avail);
            if total > 0 {
                s.ram_pct = (used as f32 * 100.0 / total as f32).clamp(0.0, 100.0);
                s.ram_used = used;
                s.ram_total = total;
            }
        }

        // --- GPU ---
        s.gpu_pct = read_gpu_percent();

        // --- Red ---
        if let Some((rx, tx)) = read_net_bytes() {
            let now = Instant::now();
            if let Some((prx, ptx, ptime)) = self.net_prev {
                let dt = now.duration_since(ptime).as_secs_f64();
                if dt > 0.05 {
                    s.net_down = rx.saturating_sub(prx) as f64 / dt;
                    s.net_up = tx.saturating_sub(ptx) as f64 / dt;
                }
            }
            self.net_prev = Some((rx, tx, now));
        }

        // --- Batería ---
        s.battery = read_battery();
        s
    }
}

fn read_cpu_times() -> Option<(u64, u64)> {
    let text = fs::read_to_string("/proc/stat").ok()?;
    let line = text.lines().next()?;
    let mut it = line.split_whitespace();
    if it.next()? != "cpu" {
        return None;
    }
    let values: Vec<u64> = it.filter_map(|v| v.parse().ok()).collect();
    if values.len() < 4 {
        return None;
    }
    // user, nice, system, idle, iowait, irq, softirq, steal
    let total: u64 = values.iter().take(8).sum();
    let idle: u64 = values[3] + values.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

fn read_meminfo() -> Option<(u64, u64)> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let key = it.next().unwrap_or("");
        let value = it.next().and_then(|v| v.parse::<u64>().ok());
        match key {
            "MemTotal:" => total = value,
            "MemAvailable:" => available = value,
            _ => {}
        }
    }
    let total = total?;
    let available = available?;
    Some((total, available))
}

fn read_gpu_percent() -> Option<f32> {
    let entries = fs::read_dir("/sys/class/drm").ok()?;
    let mut best: Option<f32> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let path = entry.path().join("device/gpu_busy_percent");
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        if let Ok(v) = text.trim().parse::<f32>() {
            if v.is_finite() {
                let v = v.clamp(0.0, 100.0);
                best = Some(best.map_or(v, |b| b.max(v)));
            }
        }
    }
    best
}

fn read_net_bytes() -> Option<(u64, u64)> {
    let text = fs::read_to_string("/proc/net/dev").ok()?;
    let mut rx_total: u64 = 0;
    let mut tx_total: u64 = 0;
    for line in text.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface.trim();
        if iface == "lo" || iface.starts_with("veth") || iface.starts_with("docker") {
            continue;
        }
        let cols: Vec<&str> = rest.split_whitespace().collect();
        if cols.len() < 9 {
            continue;
        }
        let rx = cols[0].parse::<u64>().unwrap_or(0);
        let tx = cols[8].parse::<u64>().unwrap_or(0);
        rx_total = rx_total.saturating_add(rx);
        tx_total = tx_total.saturating_add(tx);
    }
    Some((rx_total, tx_total))
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_battery() -> Option<Battery> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    let mut found: Option<Battery> = None;
    for entry in entries.flatten() {
        let dir = entry.path();
        let Some(kind) = read_trimmed(&dir.join("type")) else {
            continue;
        };
        if kind != "Battery" {
            continue;
        }
        let Some(capacity) = read_trimmed(&dir.join("capacity"))
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
        else {
            continue;
        };
        let status = read_trimmed(&dir.join("status")).unwrap_or_default();
        let battery = Battery {
            percent: capacity.clamp(0.0, 100.0),
            charging: status.eq_ignore_ascii_case("Charging") || status.eq_ignore_ascii_case("Full"),
        };
        if found.is_none() {
            found = Some(battery);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_has_sane_values() {
        let mut sampler = Sampler::new();
        let first = sampler.sample();
        std::thread::sleep(std::time::Duration::from_millis(60));
        let second = sampler.sample();
        for s in [first, second] {
            assert!((0.0..=100.0).contains(&s.cpu_pct));
            assert!((0.0..=100.0).contains(&s.ram_pct));
            assert!(s.ram_total > 0 || !Path::new("/proc/meminfo").exists());
        }
    }
}
