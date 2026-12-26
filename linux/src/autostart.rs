// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Inicio automático en Linux mediante `~/.config/autostart/*.desktop`
//! (especificación XDG Autostart).

use std::fs;
use std::path::PathBuf;

use crate::config::config_home;

const FILE_NAME: &str = "rendimiento-widget.desktop";

fn autostart_path() -> Option<PathBuf> {
    config_home().map(|p| p.join("autostart").join(FILE_NAME))
}

/// Escapa un argumento para la clave `Exec=` de un archivo .desktop.
fn desktop_exec_arg(arg: &str) -> String {
    let mut out = String::from("\"");
    for ch in arg.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn is_enabled() -> bool {
    autostart_path().map(|p| p.is_file()).unwrap_or(false)
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let Some(path) = autostart_path() else {
        return Err("No se pudo determinar la carpeta de configuración del usuario.".to_string());
    };
    if !enable {
        match fs::remove_file(&path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("No se pudo quitar {}: {e}", path.display())),
        }
    }
    let exe = std::env::current_exe()
        .map_err(|e| format!("No se pudo localizar el ejecutable: {e}"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    }
    let exe_str = exe.to_string_lossy();
    let content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name=Rendimiento\n\
         Comment=Widget de rendimiento (CPU, memoria, GPU, red y batería)\n\
         Exec={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        desktop_exec_arg(&exe_str)
    );
    fs::write(&path, content).map_err(|e| format!("No se pudo escribir {}: {e}", path.display()))
}
