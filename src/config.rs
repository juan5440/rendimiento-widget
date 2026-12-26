// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Configuración persistente (posición, opacidad, siempre encima).
//! Se guarda en `%APPDATA%\RendimientoWidget\config.ini`.

use std::fs;
use std::path::PathBuf;

pub const OPACITY_MIN: f32 = 0.20;
pub const OPACITY_MAX: f32 = 1.0;
pub const OPACITY_DEFAULT: f32 = 0.80;

pub struct Config {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub opacity: f32,
    pub topmost: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            opacity: OPACITY_DEFAULT,
            topmost: true,
        }
    }
}

impl Config {
    fn path() -> Option<PathBuf> {
        std::env::var_os("APPDATA")
            .map(|p| PathBuf::from(p).join("RendimientoWidget").join("config.ini"))
    }

    pub fn load() -> Self {
        let mut cfg = Config::default();
        let Some(path) = Self::path() else {
            return cfg;
        };
        let Ok(text) = fs::read_to_string(path) else {
            return cfg;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "x" => cfg.x = value.parse::<i32>().ok(),
                "y" => cfg.y = value.parse::<i32>().ok(),
                "opacity" => {
                    if let Ok(v) = value.parse::<f32>() {
                        if v.is_finite() {
                            cfg.opacity = v;
                        }
                    }
                }
                "topmost" => cfg.topmost = value == "1" || value.eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
        cfg.opacity = cfg.opacity.clamp(OPACITY_MIN, OPACITY_MAX);
        cfg
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let mut text = String::new();
        if let (Some(x), Some(y)) = (self.x, self.y) {
            text.push_str(&format!("x={x}\ny={y}\n"));
        }
        text.push_str(&format!("opacity={:.3}\n", self.opacity));
        text.push_str(&format!("topmost={}\n", if self.topmost { 1 } else { 0 }));
        let _ = fs::write(path, text);
    }
}
