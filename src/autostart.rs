// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Inicio automático con Windows mediante la clave `Run` del usuario actual
//! (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`). No requiere permisos
//! de administrador ni acceso al registro de otros usuarios.

use std::ptr::null_mut;

use crate::ffi::*;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "RendimientoWidget";

/// Indica si el widget está registrado para iniciarse con Windows.
pub fn is_enabled() -> bool {
    unsafe {
        let key_path = wide(RUN_KEY);
        let mut key: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_path.as_ptr(), 0, KEY_QUERY_VALUE, &mut key)
            != ERROR_SUCCESS
        {
            return false;
        }
        let name = wide(VALUE_NAME);
        let mut size: u32 = 0;
        let status = RegQueryValueExW(
            key,
            name.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut size,
        );
        RegCloseKey(key);
        status == ERROR_SUCCESS
    }
}

/// Activa o desactiva el inicio automático. Devuelve `true` si todo fue bien.
pub fn set_enabled(enable: bool) -> bool {
    unsafe {
        let key_path = wide(RUN_KEY);
        let mut key: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_path.as_ptr(), 0, KEY_SET_VALUE, &mut key)
            != ERROR_SUCCESS
        {
            return false;
        }
        let name = wide(VALUE_NAME);
        let ok = if enable {
            match std::env::current_exe() {
                Ok(exe) => {
                    let command = format!("\"{}\"", exe.display());
                    let command_w = wide(&command);
                    RegSetValueExW(
                        key,
                        name.as_ptr(),
                        0,
                        REG_SZ,
                        command_w.as_ptr() as *const u8,
                        (command_w.len() * 2) as u32,
                    ) == ERROR_SUCCESS
                }
                Err(_) => false,
            }
        } else {
            let status = RegDeleteValueW(key, name.as_ptr());
            status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND
        };
        RegCloseKey(key);
        ok
    }
}
