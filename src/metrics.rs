// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Recolección de métricas del sistema con el mínimo coste posible.
//!
//! - CPU: `GetSystemTimes` (dos llamadas a kernel32 por segundo).
//! - RAM: `GlobalMemoryStatusEx`.
//! - GPU: contador PDH `\GPU Engine(*)\Utilization Percentage` (se agrupa por
//!   motor y se toma el más cargado, igual que hace el Administrador de tareas).
//! - Red: `GetIfTable2` (tabla de interfaces, deltas de bytes por segundo).
//! - Batería: `GetSystemPowerStatus`.

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::slice;
use std::time::Instant;

use crate::ffi::*;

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
    cpu_prev: Option<(u64, u64, u64)>,
    net_prev: Option<((u64, u64), Instant)>,
    gpu_query: *mut c_void,
    gpu_counter: *mut c_void,
    gpu_has_value: bool,
    gpu_last: f32,
}

impl Sampler {
    pub fn new() -> Self {
        let mut s = Sampler {
            cpu_prev: None,
            net_prev: None,
            gpu_query: null_mut(),
            gpu_counter: null_mut(),
            gpu_has_value: false,
            gpu_last: 0.0,
        };
        unsafe {
            if let Some((q, c)) = gpu_open() {
                s.gpu_query = q;
                s.gpu_counter = c;
                // Primera recogida: establece la línea base del contador.
                PdhCollectQueryData(s.gpu_query);
            }
        }
        s
    }

    pub fn sample(&mut self) -> Sample {
        let mut out = Sample {
            battery: read_battery(),
            ..Sample::default()
        };

        // --- CPU ---
        if let Some((idle, kernel, user)) = read_cpu_times() {
            if let Some((p_idle, p_kernel, p_user)) = self.cpu_prev {
                let d_idle = idle.saturating_sub(p_idle);
                let d_total = kernel
                    .saturating_sub(p_kernel)
                    .saturating_add(user.saturating_sub(p_user));
                if d_total > 0 {
                    let busy = d_total.saturating_sub(d_idle);
                    out.cpu_pct = ((busy as f64 / d_total as f64) * 100.0).clamp(0.0, 100.0) as f32;
                }
            }
            self.cpu_prev = Some((idle, kernel, user));
        }

        // --- RAM ---
        let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 && mem.ullTotalPhys > 0 {
            out.ram_total = mem.ullTotalPhys;
            out.ram_used = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
            out.ram_pct = ((out.ram_used as f64 / out.ram_total as f64) * 100.0).clamp(0.0, 100.0) as f32;
        }

        // --- GPU ---
        if !self.gpu_query.is_null() {
            if let Some(v) = unsafe { gpu_sample(self.gpu_query, self.gpu_counter) } {
                self.gpu_has_value = true;
                self.gpu_last = v;
            }
            // Si el contador existe, la fila se muestra desde el principio
            // (0 % hasta que llegue la primera medición válida).
            out.gpu_pct = Some(if self.gpu_has_value { self.gpu_last } else { 0.0 });
        }

        // --- Red ---
        let counters = read_net_counters();
        let now = Instant::now();
        if let Some(((in0, out0), t0)) = self.net_prev {
            let dt = now.duration_since(t0).as_secs_f64();
            if dt >= 0.2 {
                let d_in = counters.0.saturating_sub(in0) as f64;
                let d_out = counters.1.saturating_sub(out0) as f64;
                out.net_down = d_in / dt;
                out.net_up = d_out / dt;
                self.net_prev = Some((counters, now));
            }
        } else {
            self.net_prev = Some((counters, now));
        }

        out
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        if !self.gpu_query.is_null() {
            unsafe {
                PdhCloseQuery(self.gpu_query);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// CPU
// ---------------------------------------------------------------------------

fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

fn read_cpu_times() -> Option<(u64, u64, u64)> {
    unsafe {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 {
            return None;
        }
        Some((
            filetime_to_u64(idle),
            filetime_to_u64(kernel),
            filetime_to_u64(user),
        ))
    }
}

// ---------------------------------------------------------------------------
// GPU (PDH)
// ---------------------------------------------------------------------------

/// Crea la consulta PDH. Devuelve `(query, counter)` o `None` si el sistema
/// no expone el contador de motores GPU.
unsafe fn gpu_open() -> Option<(*mut c_void, *mut c_void)> {
    let mut query: *mut c_void = null_mut();
    if PdhOpenQueryW(null(), 0, &mut query) != 0 || query.is_null() {
        return None;
    }
    let path = wide("\\GPU Engine(*)\\Utilization Percentage");
    let mut counter: *mut c_void = null_mut();
    if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 || counter.is_null() {
        PdhCloseQuery(query);
        return None;
    }
    Some((query, counter))
}

/// Recoge una muestra del contador de GPU y devuelve el motor más cargado.
unsafe fn gpu_sample(query: *mut c_void, counter: *mut c_void) -> Option<f32> {
    // La primera llamada de `PdhCollectQueryData` ya se hizo al abrir.
    // La segunda (y siguientes) ya permiten calcular tasas.
    if PdhCollectQueryData(query) != 0 {
        return None;
    }
    let fmt = PDH_FMT_DOUBLE | PDH_FMT_NOCAP100;
    let mut size: u32 = 0;
    let mut count: u32 = 0;
    let mut status = PdhGetFormattedCounterArrayW(counter, fmt, &mut size, &mut count, null_mut());
    if status != PDH_MORE_DATA || size == 0 {
        return None;
    }
    let mut buf: Vec<u8> = vec![0u8; size as usize];
    status = PdhGetFormattedCounterArrayW(
        counter,
        fmt,
        &mut size,
        &mut count,
        buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W,
    );
    if status != 0 || count == 0 {
        return None;
    }
    let items = slice::from_raw_parts(
        buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
        count as usize,
    );

    // Cada instancia se llama parecido a:
    //   pid_1234_luid_0x00000000_0x0000C4B3_phys_0_eng_0_engtype_3D
    // Sumamos por motor (todo lo que va después de "luid_") y nos quedamos
    // con el motor más utilizado.
    let mut engines: Vec<(String, f64)> = Vec::new();
    for item in items {
        let cs = item.FmtValue.CStatus;
        if cs != 0 && cs != 1 {
            continue;
        }
        let value = item.FmtValue.value.doubleValue;
        if !value.is_finite() || value < 0.0 {
            continue;
        }
        if item.szName.is_null() {
            continue;
        }
        let mut len = 0usize;
        while *item.szName.add(len) != 0 && len < 512 {
            len += 1;
        }
        let name = String::from_utf16_lossy(slice::from_raw_parts(item.szName, len));
        let key = match name.find("_luid_") {
            Some(pos) => &name[pos..],
            None => name.as_str(),
        };
        if let Some(entry) = engines.iter_mut().find(|(k, _)| k == key) {
            entry.1 += value;
        } else {
            engines.push((key.to_string(), value));
        }
    }
    if engines.is_empty() {
        return None;
    }
    let busiest = engines.iter().map(|(_, v)| *v).fold(0.0f64, f64::max);
    Some(busiest.clamp(0.0, 100.0) as f32)
}

// ---------------------------------------------------------------------------
// Red
// ---------------------------------------------------------------------------

/// Devuelve `(bytes_recibidos, bytes_enviados)` sumando todas las interfaces
/// físicas/virtuales activas (se excluyen loopback y túneles para no contar
/// el tráfico dos veces).
fn read_net_counters() -> (u64, u64) {
    let mut total_in: u64 = 0;
    let mut total_out: u64 = 0;
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = null_mut();
        if GetIfTable2(&mut table) == 0 && !table.is_null() {
            let n = (*table).NumEntries as usize;
            let rows = slice::from_raw_parts((*table).Table.as_ptr(), n);
            for r in rows {
                if r.Type == IF_TYPE_SOFTWARE_LOOPBACK || r.Type == IF_TYPE_TUNNEL {
                    continue;
                }
                if r.OperStatus != IF_OPER_STATUS_UP {
                    continue;
                }
                total_in = total_in.wrapping_add(r.InOctets);
                total_out = total_out.wrapping_add(r.OutOctets);
            }
            FreeMibTable(table as *const c_void);
        }
    }
    (total_in, total_out)
}

// ---------------------------------------------------------------------------
// Batería
// ---------------------------------------------------------------------------

fn read_battery() -> Option<Battery> {
    unsafe {
        let mut s = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut s) == 0 {
            return None;
        }
        // 128 = sin batería (equipo de escritorio); 255 = porcentaje desconocido.
        if (s.BatteryFlag & 128) != 0 || s.BatteryLifePercent == 255 {
            return None;
        }
        Some(Battery {
            percent: s.BatteryLifePercent as f32,
            charging: (s.BatteryFlag & 8) != 0,
        })
    }
}
