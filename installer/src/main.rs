// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Instalador y desinstalador de Rendimiento (Windows 10/11 x64).
//!
//! - Instala solo para el usuario actual en
//!   `%LOCALAPPDATA%\Programs\Rendimiento` (no pide administrador).
//! - Crea accesos directos, registra la entrada de «Aplicaciones instaladas»
//!   y, opcionalmente, el inicio con Windows.
//! - El ejecutable del widget va incrustado en este instalador.
//! - También sirve como desinstalador (`--uninstall`).

#![windows_subsystem = "windows"]
#![allow(clippy::missing_safety_doc)]

mod ffi;

use core::ffi::c_void;

use std::cell::UnsafeCell;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process;
use std::ptr::{null, null_mut};
use std::time::Duration;

use ffi::*;

const VERSION: &str = "1.1.0";
const APP_NAME: &str = "Rendimiento";
const WIDGET_EXE: &str = "Rendimiento.exe";
const SETUP_EXE: &str = "RendimientoSetup.exe";
const WIDGET_CLASS: &str = "RendimientoWidgetClass";
const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RendimientoWidget";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "RendimientoWidget";
const PROJECT_URL: &str = "https://github.com/juan5440/rendimiento-widget";
const CLASS_NAME: &str = "RendimientoSetupWindowClass";
const WINDOW_TITLE: &str = "Instalador de Rendimiento";

/// Widget compilado que el instalador copia al equipo del usuario.
const PAYLOAD: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/payload/Rendimiento.exe"));

const ID_INSTALL: usize = 101;
const ID_UNINSTALL: usize = 102;
const ID_CLOSE: usize = 103;
const ID_OPT_AUTOSTART: usize = 201;
const ID_OPT_DESKTOP: usize = 202;
const ID_OPT_RUN: usize = 203;

const LOGICAL_W: i32 = 580;
const LOGICAL_H: i32 = 512;

// ---------------------------------------------------------------------------
// Carpetas conocidas de Windows
// ---------------------------------------------------------------------------

const FOLDERID_LOCAL_APPDATA: GUID = GUID {
    data1: 0xF1B3_2785,
    data2: 0x6FBA,
    data3: 0x4FCF,
    data4: [0x9D, 0x55, 0x7B, 0x8E, 0x7F, 0x15, 0x70, 0x91],
};
const FOLDERID_ROAMING_APPDATA: GUID = GUID {
    data1: 0x3EB6_85DB,
    data2: 0x65F9,
    data3: 0x4CF6,
    data4: [0xA0, 0x3A, 0xE3, 0xEF, 0x65, 0x72, 0x9F, 0x3D],
};
const FOLDERID_PROGRAMS: GUID = GUID {
    data1: 0xA77F_5D77,
    data2: 0x2E2B,
    data3: 0x44C3,
    data4: [0xA6, 0xA2, 0xAB, 0xA6, 0x01, 0x05, 0x4A, 0x51],
};
const FOLDERID_DESKTOP: GUID = GUID {
    data1: 0xB4BF_CC3A,
    data2: 0xDB2C,
    data3: 0x424C,
    data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};

const CLSID_SHELL_LINK: GUID = GUID {
    data1: 0x0002_1401,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_ISHELL_LINK_W: GUID = GUID {
    data1: 0x0002_14F9,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_IPERSIST_FILE: GUID = GUID {
    data1: 0x0000_010B,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let mut p: *mut u16 = null_mut();
        let hr = SHGetKnownFolderPath(id, 0, null_mut(), &mut p);
        if hr < 0 || p.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        let path = PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, len)));
        CoTaskMemFree(p as *mut c_void);
        Some(path)
    }
}

fn install_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_LOCAL_APPDATA).map(|p| p.join("Programs").join(APP_NAME))
}

fn config_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_ROAMING_APPDATA).map(|p| p.join("RendimientoWidget"))
}

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

fn wide_os(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(core::iter::once(0)).collect()
}

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn message_box(owner: HWND, text: &str, title: &str, flags: u32) -> i32 {
    unsafe {
        let t = wide(text);
        let c = wide(title);
        MessageBoxW(owner, t.as_ptr(), c.as_ptr(), flags)
    }
}

fn quote_arg(a: &str) -> String {
    if a.is_empty() {
        return "\"\"".to_string();
    }
    if a.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        format!("\"{}\"", a.replace('"', "\\\""))
    } else {
        a.to_string()
    }
}

// ---------------------------------------------------------------------------
// Registro de Windows
// ---------------------------------------------------------------------------

unsafe fn reg_open(root: HKEY, subkey: &str, access: u32) -> Option<HKEY> {
    let mut h: HKEY = null_mut();
    let sk = wide(subkey);
    if RegOpenKeyExW(root, sk.as_ptr(), 0, access, &mut h) == 0 && !h.is_null() {
        Some(h)
    } else {
        None
    }
}

unsafe fn reg_create(root: HKEY, subkey: &str) -> Result<HKEY, String> {
    let mut h: HKEY = null_mut();
    let sk = wide(subkey);
    let st = RegCreateKeyExW(
        root,
        sk.as_ptr(),
        0,
        null_mut(),
        0,
        HKEY_SET_VALUE | KEY_QUERY_VALUE,
        null_mut(),
        &mut h,
        null_mut(),
    );
    if st != 0 || h.is_null() {
        Err(format!(
            "No se pudo abrir la clave del Registro ({subkey}, código {st})."
        ))
    } else {
        Ok(h)
    }
}

unsafe fn set_sz(h: HKEY, name: &str, data: &str) -> LSTATUS {
    let n = wide(name);
    let d = wide(data);
    RegSetValueExW(
        h,
        n.as_ptr(),
        0,
        REG_SZ,
        d.as_ptr() as *const u8,
        (d.len() * 2) as u32,
    )
}

unsafe fn set_dw(h: HKEY, name: &str, data: u32) -> LSTATUS {
    let n = wide(name);
    let bytes = data.to_le_bytes();
    RegSetValueExW(h, n.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4)
}

fn reg_set_string(root: HKEY, subkey: &str, value: &str, data: &str) -> Result<(), String> {
    unsafe {
        let h = reg_create(root, subkey)?;
        let st = set_sz(h, value, data);
        RegCloseKey(h);
        if st != 0 {
            Err(format!("No se pudo escribir el valor {value} (código {st})."))
        } else {
            Ok(())
        }
    }
}

fn reg_delete_value(root: HKEY, subkey: &str, value: &str) {
    unsafe {
        if let Some(h) = reg_open(root, subkey, HKEY_SET_VALUE) {
            let n = wide(value);
            let _ = RegDeleteValueW(h, n.as_ptr());
            RegCloseKey(h);
        }
    }
}

fn reg_delete_key(root: HKEY, subkey: &str) {
    unsafe {
        let sk = wide(subkey);
        // La clave de desinstalación solo contiene valores, no subclaves.
        let _ = RegDeleteKeyW(root, sk.as_ptr());
    }
}

fn reg_key_exists(root: HKEY, subkey: &str) -> bool {
    unsafe {
        if let Some(h) = reg_open(root, subkey, KEY_QUERY_VALUE) {
            RegCloseKey(h);
            true
        } else {
            false
        }
    }
}

fn reg_value_exists(root: HKEY, subkey: &str, value: &str) -> bool {
    unsafe {
        let Some(h) = reg_open(root, subkey, KEY_QUERY_VALUE) else {
            return false;
        };
        let n = wide(value);
        let mut size: u32 = 0;
        let st = RegQueryValueExW(h, n.as_ptr(), null_mut(), null_mut(), null_mut(), &mut size);
        RegCloseKey(h);
        st == 0 || st == 234
    }
}

// ---------------------------------------------------------------------------
// Accesos directos (.lnk) mediante COM
// ---------------------------------------------------------------------------

unsafe fn vfunc<T: Copy>(obj: *mut c_void, index: usize) -> T {
    let vtbl = *(obj as *const *const usize);
    std::mem::transmute_copy(&*vtbl.add(index))
}

type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
type QiFn = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
type SetPathFn = unsafe extern "system" fn(*mut c_void, *const u16) -> i32;
type SetStringFn = unsafe extern "system" fn(*mut c_void, *const u16) -> i32;
type SetIconFn = unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32;
type SaveFn = unsafe extern "system" fn(*mut c_void, *const u16, BOOL) -> i32;

fn create_shortcut(lnk: &Path, target: &Path, workdir: &Path, desc: &str) -> Result<(), String> {
    unsafe {
        let init = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let need_uninit = init >= 0;
        let mut link: *mut c_void = null_mut();
        let hr = CoCreateInstance(
            &CLSID_SHELL_LINK,
            null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut link,
        );
        if hr < 0 || link.is_null() {
            if need_uninit {
                CoUninitialize();
            }
            return Err(format!("No se pudo crear el acceso directo (0x{:08X}).", hr as u32));
        }

        let target_w = wide_os(target.as_os_str());
        let workdir_w = wide_os(workdir.as_os_str());
        let desc_w = wide(desc);

        let set_path: SetPathFn = vfunc(link, 20);
        let _ = set_path(link, target_w.as_ptr());
        let set_desc: SetStringFn = vfunc(link, 7);
        let _ = set_desc(link, desc_w.as_ptr());
        let set_wd: SetStringFn = vfunc(link, 9);
        let _ = set_wd(link, workdir_w.as_ptr());
        let set_args: SetStringFn = vfunc(link, 11);
        let empty = wide("");
        let _ = set_args(link, empty.as_ptr());
        let set_icon: SetIconFn = vfunc(link, 17);
        let _ = set_icon(link, target_w.as_ptr(), 0);

        let mut pf: *mut c_void = null_mut();
        let qi: QiFn = vfunc(link, 0);
        let mut save_hr = qi(link, &IID_IPERSIST_FILE, &mut pf);
        if save_hr >= 0 && !pf.is_null() {
            if let Some(parent) = lnk.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let lnk_w = wide_os(lnk.as_os_str());
            let save: SaveFn = vfunc(pf, 6);
            save_hr = save(pf, lnk_w.as_ptr(), 1);
            let release: ReleaseFn = vfunc(pf, 2);
            release(pf);
        }
        let release: ReleaseFn = vfunc(link, 2);
        release(link);
        if need_uninit {
            CoUninitialize();
        }
        if save_hr < 0 {
            Err(format!(
                "No se pudo guardar el acceso directo {} (0x{:08X}).",
                lnk.display(),
                save_hr as u32
            ))
        } else {
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// Métricas de confianza: proceso del widget, i18n, etc.
// ---------------------------------------------------------------------------

fn widget_pids() -> Vec<u32> {
    let mut pids = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return pids;
        }
        let mut pe: PROCESSENTRY32W = core::mem::zeroed();
        pe.dwSize = core::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let end = pe
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.szExeFile.len());
                let name = OsString::from_wide(&pe.szExeFile[..end]);
                if pe.th32ProcessID != 0
                    && pe.th32ProcessID != process::id()
                    && name.to_string_lossy().eq_ignore_ascii_case(WIDGET_EXE)
                {
                    pids.push(pe.th32ProcessID);
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    pids
}

/// Cierra el widget si está en marcha (primero con WM_CLOSE, luego a la
/// fuerza si no responde) para poder actualizar o desinstalar sus archivos.
fn stop_widget() {
    unsafe {
        let cls = wide(WIDGET_CLASS);
        let title = wide(APP_NAME);
        let hwnd = FindWindowW(cls.as_ptr(), title.as_ptr());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        for _ in 0..20 {
            if widget_pids().is_empty() {
                return;
            }
            Sleep(100);
        }
        for pid in widget_pids() {
            let h = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, pid);
            if !h.is_null() {
                let _ = TerminateProcess(h, 1);
                WaitForSingleObject(h, 2000);
                CloseHandle(h);
            }
        }
        for _ in 0..10 {
            if widget_pids().is_empty() {
                break;
            }
            Sleep(100);
        }
    }
}

fn wait_for_pid(pid: u32, timeout_ms: u32) {
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, timeout_ms);
            CloseHandle(h);
        }
    }
    std::thread::sleep(Duration::from_millis(150));
}

fn write_file_retry(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut last = String::new();
    for i in 0..25 {
        match fs::write(path, data) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = e.to_string();
                if i < 24 {
                    std::thread::sleep(Duration::from_millis(150));
                }
            }
        }
    }
    Err(format!("No se pudo escribir {}: {last}", path.display()))
}

fn remove_file_retry(path: &Path) -> Result<(), String> {
    let mut last = String::new();
    for i in 0..25 {
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                last = e.to_string();
                if i < 24 {
                    std::thread::sleep(Duration::from_millis(150));
                }
            }
        }
    }
    Err(format!("No se pudo eliminar {}: {last}", path.display()))
}

fn spawn_exe(exe: &Path, args: &[String], dir: &Path, hidden: bool) -> Result<u32, String> {
    unsafe {
        let mut cmdline: Vec<u16> = Vec::new();
        cmdline.push(b'"' as u16);
        cmdline.extend(exe.as_os_str().encode_wide());
        cmdline.push(b'"' as u16);
        for a in args {
            cmdline.push(b' ' as u16);
            cmdline.extend(quote_arg(a).encode_utf16());
        }
        cmdline.push(0);
        let exe_w = wide_os(exe.as_os_str());
        let dir_w = wide_os(dir.as_os_str());
        let mut si: STARTUPINFOW = core::mem::zeroed();
        si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
        if !hidden {
            si.dwFlags = STARTF_USESHOWWINDOW;
            si.wShowWindow = SW_SHOWNORMAL as u16;
        }
        let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
        let flags = if hidden { CREATE_NO_WINDOW } else { 0 };
        let ok = CreateProcessW(
            exe_w.as_ptr(),
            cmdline.as_mut_ptr(),
            null_mut(),
            null_mut(),
            0,
            flags,
            null_mut(),
            dir_w.as_ptr(),
            &mut si,
            &mut pi,
        );
        if ok == 0 {
            return Err(format!(
                "No se pudo iniciar {} (error {}).",
                exe.display(),
                GetLastError()
            ));
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        Ok(pi.dwProcessId)
    }
}

/// Programa una tarea oculta de `cmd.exe` que borra el ejecutable temporal
/// una vez que este proceso ha terminado.
fn self_delete(path: &Path) {
    unsafe {
        let cmd = std::env::var_os("COMSPEC")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("cmd.exe"));
        let line = format!(
            "\"{}\" /C ping -n 2 127.0.0.1 >nul & del /f /q \"{}\"",
            cmd.display(),
            path.display()
        );
        let mut cmdline: Vec<u16> = line.encode_utf16().chain(core::iter::once(0)).collect();
        let app_w = wide_os(cmd.as_os_str());
        let mut si: STARTUPINFOW = core::mem::zeroed();
        si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
        if CreateProcessW(
            app_w.as_ptr(),
            cmdline.as_mut_ptr(),
            null_mut(),
            null_mut(),
            0,
            CREATE_NO_WINDOW,
            null_mut(),
            null(),
            &mut si,
            &mut pi,
        ) != 0
        {
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
        }
    }
}

// ---------------------------------------------------------------------------
// Instalación
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct InstallOpts {
    autostart: bool,
    desktop: bool,
    run: bool,
}

impl Default for InstallOpts {
    fn default() -> Self {
        Self {
            autostart: true,
            desktop: true,
            run: true,
        }
    }
}

fn do_install(opts: &InstallOpts) -> Result<(), String> {
    let dir = install_dir()
        .ok_or_else(|| "No se pudo determinar la carpeta de instalación.".to_string())?;
    stop_widget();
    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear la carpeta {}: {e}", dir.display()))?;

    let widget = dir.join(WIDGET_EXE);
    write_file_retry(&widget, PAYLOAD)
        .map_err(|e| format!("No se pudo copiar {WIDGET_EXE}: {e}"))?;

    // Copia del instalador para poder desinstalar desde Configuración.
    let setup_dst = dir.join(SETUP_EXE);
    let me = std::env::current_exe()
        .map_err(|e| format!("No se pudo localizar el instalador: {e}"))?;
    let same = match (fs::canonicalize(&me), fs::canonicalize(&setup_dst)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        let bytes = fs::read(&me)
            .map_err(|e| format!("No se pudo leer el instalador para copiarlo: {e}"))?;
        write_file_retry(&setup_dst, &bytes)
            .map_err(|e| format!("No se pudo copiar {SETUP_EXE}: {e}"))?;
    }

    // Accesos directos.
    let desc = "Widget de rendimiento para Windows 11";
    let start_lnk = known_folder(&FOLDERID_PROGRAMS).map(|p| p.join("Rendimiento.lnk"));
    if let Some(lnk) = &start_lnk {
        create_shortcut(lnk, &widget, &dir, desc)?;
    }
    if let Some(desktop) = known_folder(&FOLDERID_DESKTOP) {
        let lnk = desktop.join("Rendimiento.lnk");
        if opts.desktop {
            create_shortcut(&lnk, &widget, &dir, desc)?;
        } else {
            let _ = fs::remove_file(&lnk);
        }
    }

    // Inicio con Windows.
    let widget_quoted = format!("\"{}\"", widget.display());
    if opts.autostart {
        reg_set_string(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE, &widget_quoted)?;
    } else {
        reg_delete_value(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
    }

    // Entrada en Configuración → Aplicaciones → Aplicaciones instaladas.
    let total = fs::metadata(&widget).map(|m| m.len()).unwrap_or(0)
        + fs::metadata(&setup_dst).map(|m| m.len()).unwrap_or(0);
    let est_kb = ((total + 512) / 1024) as u32;
    let display_icon = format!("\"{}\",0", widget.display());
    let uninstall_cmd = format!("\"{}\" --uninstall", setup_dst.display());
    let quiet_uninstall = format!("\"{}\" --uninstall --silent", setup_dst.display());
    let location = dir.display().to_string();

    unsafe {
        let h = reg_create(HKEY_CURRENT_USER, UNINSTALL_KEY)?;
        let mut codes = vec![
            set_sz(h, "DisplayName", APP_NAME),
            set_sz(h, "DisplayVersion", VERSION),
            set_sz(h, "Publisher", "Juan Gabriel Soto"),
            set_sz(h, "DisplayIcon", &display_icon),
            set_sz(h, "InstallLocation", &location),
            set_sz(h, "UninstallString", &uninstall_cmd),
            set_sz(h, "QuietUninstallString", &quiet_uninstall),
            set_sz(h, "HelpLink", PROJECT_URL),
            set_sz(h, "URLInfoAbout", PROJECT_URL),
            set_dw(h, "NoModify", 1),
            set_dw(h, "NoRepair", 1),
            set_dw(h, "EstimatedSize", est_kb),
        ];
        RegCloseKey(h);
        codes.retain(|&c| c != 0);
        if !codes.is_empty() {
            return Err(format!(
                "No se pudo registrar la entrada de desinstalación (código {}).",
                codes[0]
            ));
        }
    }

    if opts.run {
        spawn_exe(&widget, &[], &dir, false)
            .map_err(|e| format!("Rendimiento se instaló, pero no se pudo iniciar: {e}"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Desinstalación
// ---------------------------------------------------------------------------

fn perform_uninstall(purge_config: bool) -> Result<(), String> {
    stop_widget();
    let mut errors: Vec<String> = Vec::new();

    // Accesos directos.
    for folder in [FOLDERID_PROGRAMS, FOLDERID_DESKTOP] {
        if let Some(p) = known_folder(&folder) {
            if let Err(e) = remove_file_retry(&p.join("Rendimiento.lnk")) {
                errors.push(e);
            }
        }
    }

    // Archivos instalados.
    if let Some(dir) = install_dir() {
        for name in [
            WIDGET_EXE,
            SETUP_EXE,
            "Rendimiento.exe.new",
            "RendimientoSetup.exe.new",
        ] {
            if let Err(e) = remove_file_retry(&dir.join(name)) {
                errors.push(e);
            }
        }
        // Quitar la carpeta si ha quedado vacía (no borra archivos ajenos).
        let _ = fs::remove_dir(&dir);
    }

    // Registro.
    reg_delete_value(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
    reg_delete_key(HKEY_CURRENT_USER, UNINSTALL_KEY);

    // Configuración del usuario (opcional).
    if purge_config {
        if let Some(cfg) = config_dir() {
            if cfg.exists() {
                if let Err(e) = fs::remove_dir_all(&cfg) {
                    errors.push(format!("No se pudo borrar {}: {e}", cfg.display()));
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

/// Copia este ejecutable a %TEMP% y lo relanza como desinstalador, para poder
/// borrar también el instalador que está en la carpeta de instalación.
fn stage_uninstall(purge_config: bool, silent: bool) -> Result<u32, String> {
    let me = std::env::current_exe()
        .map_err(|e| format!("No se pudo localizar el instalador: {e}"))?;
    let temp_dir = std::env::temp_dir();
    let temp = temp_dir.join(format!("RendimientoUninstall-{}.exe", process::id()));
    let _ = fs::remove_file(&temp);
    fs::copy(&me, &temp)
        .map_err(|e| format!("No se pudo preparar la desinstalación en {temp:?}: {e}"))?;
    let mut args = vec![
        "--uninstall-run".to_string(),
        format!("--wait-pid={}", process::id()),
    ];
    if purge_config {
        args.push("--purge-config".to_string());
    }
    if silent {
        args.push("--silent".to_string());
    }
    spawn_exe(&temp, &args, &temp_dir, false)
}

fn confirm_uninstall(owner: HWND) -> Option<bool> {
    let text = "¿Desinstalar Rendimiento?\n\n\
        Sí: desinstala y conserva la configuración (posición, opacidad y «siempre encima»).\n\
        No: desinstala y borra también la configuración.\n\
        Cancelar: no hace nada.";
    let r = message_box(
        owner,
        text,
        "Desinstalar Rendimiento",
        MB_YESNOCANCEL | MB_ICONQUESTION | MB_DEFBUTTON3,
    );
    match r {
        IDYES => Some(false),
        IDNO => Some(true),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Interfaz gráfica del instalador
// ---------------------------------------------------------------------------

struct UiCell(UnsafeCell<*mut UiState>);
unsafe impl Sync for UiCell {}
static UI_STATE: UiCell = UiCell(UnsafeCell::new(null_mut()));

unsafe fn ui_ptr() -> *mut UiState {
    *UI_STATE.0.get()
}

unsafe fn ui_mut() -> Option<&'static mut UiState> {
    let p = ui_ptr();
    if p.is_null() {
        None
    } else {
        Some(&mut *p)
    }
}

struct UiState {
    hwnd: HWND,
    dpi: i32,
    client_w: i32,
    icon_header: HICON,
    font_title: HFONT,
    font_head: HFONT,
    font_sub: HFONT,
    font_tech: HFONT,
    font_body: HFONT,
    font_small: HFONT,
    font_control: HFONT,
    brush_white: HBRUSH,
    check_auto: HWND,
    check_desktop: HWND,
    check_run: HWND,
    btn_install: HWND,
    btn_uninstall: HWND,
    btn_close: HWND,
    lbl_desc2: HWND,
    lbl_dest_caption: HWND,
    lbl_status: HWND,
    installed: bool,
}

impl UiState {
    fn s(&self, v: i32) -> i32 {
        (v as f32 * self.dpi as f32 / 96.0).round() as i32
    }
}

impl Drop for UiState {
    fn drop(&mut self) {
        unsafe {
            for f in [
                self.font_title,
                self.font_head,
                self.font_sub,
                self.font_tech,
                self.font_body,
                self.font_small,
                self.font_control,
            ] {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            if !self.brush_white.is_null() {
                DeleteObject(self.brush_white);
            }
        }
    }
}

unsafe fn load_icon_resource(size: i32) -> HICON {
    let hinst = GetModuleHandleW(null());
    for id in [0usize, 1usize] {
        let h = LoadImageW(hinst, id as *const u16, IMAGE_ICON, size, size, 0);
        if !h.is_null() {
            return h as HICON;
        }
    }
    LoadIconW(null_mut(), IDI_APPLICATION as *const u16)
}

unsafe fn make_font(face: &str, px: i32, weight: i32, dpi: i32) -> HFONT {
    let height = -(px * dpi / 96);
    let face_w = wide(face);
    CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        0,
        0,
        CLEARTYPE_QUALITY,
        0,
        face_w.as_ptr(),
    )
}

unsafe fn make_control(
    parent: HWND,
    hinst: HINSTANCE,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    font: HFONT,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    let hwnd = CreateWindowExW(
        0,
        cls.as_ptr(),
        txt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        hinst,
        null_mut(),
    );
    if !hwnd.is_null() {
        SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1);
    }
    hwnd
}

unsafe fn build_ui(hwnd: HWND) -> UiState {
    let hinst = GetModuleHandleW(null());
    let mut dpi = GetDpiForWindow(hwnd) as i32;
    if dpi <= 0 {
        dpi = 96;
    }
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let client_w = rc.right - rc.left;

    let s = |v: i32| -> i32 { (v as f32 * dpi as f32 / 96.0).round() as i32 };

    let icon_header = load_icon_resource(s(128));
    let icon_big = load_icon_resource(s(48));
    let icon_small = load_icon_resource(s(20));
    SendMessageW(hwnd, WM_SETICON, ICON_BIG, icon_big as LPARAM);
    SendMessageW(hwnd, WM_SETICON, ICON_SMALL, icon_small as LPARAM);

    let font_title = make_font("Segoe UI Semibold", 38, FW_SEMIBOLD, dpi);
    let font_head = make_font("Segoe UI Semibold", 25, FW_SEMIBOLD, dpi);
    let font_sub = make_font("Segoe UI", 16, FW_NORMAL, dpi);
    let font_tech = make_font("Segoe UI", 12, FW_NORMAL, dpi);
    let font_body = make_font("Segoe UI", 15, FW_NORMAL, dpi);
    let font_small = make_font("Segoe UI", 13, FW_NORMAL, dpi);
    let font_control = make_font("Segoe UI", 15, FW_NORMAL, dpi);
    let brush_white = CreateSolidBrush(rgb(255, 255, 255));

    let installed = reg_key_exists(HKEY_CURRENT_USER, UNINSTALL_KEY)
        || install_dir()
            .map(|d| d.join(WIDGET_EXE).exists())
            .unwrap_or(false);

    let m = s(30);
    let cw = client_w - 2 * m;

    let _heading = make_control(
        hwnd,
        hinst,
        "STATIC",
        "Instalar Rendimiento",
        SS_LEFT | SS_NOPREFIX,
        m,
        s(164),
        cw,
        s(34),
        0,
        font_head,
    );
    let _desc1 = make_control(
        hwnd,
        hinst,
        "STATIC",
        "Se instalará solo para tu usuario actual, sin permisos de administrador.",
        SS_LEFT | SS_NOPREFIX,
        m,
        s(206),
        cw,
        s(22),
        0,
        font_body,
    );
    let lbl_desc2 = make_control(
        hwnd,
        hinst,
        "STATIC",
        "Podrás desinstalarlo cuando quieras desde Configuración → Aplicaciones.",
        SS_LEFT | SS_NOPREFIX,
        m,
        s(228),
        cw,
        s(20),
        0,
        font_small,
    );
    let lbl_dest_caption = make_control(
        hwnd,
        hinst,
        "STATIC",
        "Carpeta de instalación:",
        SS_LEFT | SS_NOPREFIX,
        m,
        s(262),
        cw,
        s(18),
        0,
        font_small,
    );
    let dest_text = install_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "—".to_string());
    let _lbl_dest = make_control(
        hwnd,
        hinst,
        "STATIC",
        &dest_text,
        SS_LEFT | SS_NOPREFIX | SS_PATHELLIPSIS,
        m,
        s(281),
        cw,
        s(20),
        0,
        font_small,
    );

    let opt_style = BS_AUTOCHECKBOX | WS_TABSTOP;
    let check_auto = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Iniciar con Windows (recomendado)",
        opt_style,
        m,
        s(314),
        cw,
        s(24),
        ID_OPT_AUTOSTART,
        font_control,
    );
    let check_desktop = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Crear un acceso directo en el escritorio",
        opt_style,
        m,
        s(342),
        cw,
        s(24),
        ID_OPT_DESKTOP,
        font_control,
    );
    let check_run = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Abrir Rendimiento al terminar la instalación",
        opt_style,
        m,
        s(370),
        cw,
        s(24),
        ID_OPT_RUN,
        font_control,
    );

    let lbl_status = make_control(
        hwnd,
        hinst,
        "STATIC",
        "",
        SS_LEFT | SS_NOPREFIX,
        m,
        s(406),
        cw,
        s(20),
        0,
        font_small,
    );

    let bw = s(132);
    let bh = s(36);
    let by = s(440);
    let btn_install = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Instalar",
        BS_DEFPUSHBUTTON | WS_TABSTOP,
        client_w - m - bw,
        by,
        bw,
        bh,
        ID_INSTALL,
        font_control,
    );
    let btn_close = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Cerrar",
        BS_PUSHBUTTON | WS_TABSTOP,
        client_w - m - bw - s(10) - s(104),
        by,
        s(104),
        bh,
        ID_CLOSE,
        font_control,
    );
    let btn_uninstall = make_control(
        hwnd,
        hinst,
        "BUTTON",
        "Desinstalar",
        BS_PUSHBUTTON | WS_TABSTOP,
        m,
        by,
        s(130),
        bh,
        ID_UNINSTALL,
        font_control,
    );

    let mut ui = UiState {
        hwnd,
        dpi,
        client_w,
        icon_header,
        font_title,
        font_head,
        font_sub,
        font_tech,
        font_body,
        font_small,
        font_control,
        brush_white,
        check_auto,
        check_desktop,
        check_run,
        btn_install,
        btn_uninstall,
        btn_close,
        lbl_desc2,
        lbl_dest_caption,
        lbl_status,
        installed,
    };

    // Estado inicial de las casillas.
    let auto_on = if installed {
        reg_value_exists(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE)
    } else {
        true
    };
    let desktop_on = if installed {
        known_folder(&FOLDERID_DESKTOP)
            .map(|d| d.join("Rendimiento.lnk").exists())
            .unwrap_or(true)
    } else {
        true
    };
    SendMessageW(
        check_auto,
        BM_SETCHECK,
        if auto_on { BST_CHECKED } else { 0 },
        0,
    );
    SendMessageW(
        check_desktop,
        BM_SETCHECK,
        if desktop_on { BST_CHECKED } else { 0 },
        0,
    );
    SendMessageW(check_run, BM_SETCHECK, BST_CHECKED, 0);

    refresh_installed_ui(&mut ui);
    ui
}

unsafe fn refresh_installed_ui(ui: &mut UiState) {
    let installed = ui.installed;
    EnableWindow(ui.btn_uninstall, installed as BOOL);
    let install_text = if installed { "Reinstalar" } else { "Instalar" };
    SetWindowTextW(ui.btn_install, wide(install_text).as_ptr());
    let status = if installed {
        format!("Rendimiento {VERSION} está instalado. Puedes reinstalar o desinstalar.")
    } else {
        format!("Listo para instalar Rendimiento {VERSION}.")
    };
    SetWindowTextW(ui.lbl_status, wide(&status).as_ptr());
}

unsafe fn paint_header(hdc: HDC, ui: &UiState) {
    let hero_h = ui.s(150);
    let rows = hero_h.max(1) as f32;

    // Degradado vertical del encabezado.
    for y in 0..hero_h {
        let t = y as f32 / rows;
        let r = (30.0 + (13.0 - 30.0) * t) as u8;
        let g = (42.0 + (20.0 - 42.0) * t) as u8;
        let b = (66.0 + (36.0 - 66.0) * t) as u8;
        let br = CreateSolidBrush(rgb(r, g, b));
        let rc = RECT {
            left: 0,
            top: y,
            right: ui.client_w,
            bottom: y + 1,
        };
        FillRect(hdc, &rc, br);
        DeleteObject(br);
    }

    // Franja de color inferior.
    let colors: [u32; 4] = [0x22d3ee, 0x818cf8, 0x34d399, 0xfbbf24];
    let bar_h = ui.s(3).max(2);
    for (i, c) in colors.iter().enumerate() {
        let left = (ui.client_w as i64 * i as i64 / 4) as i32;
        let right = if i == 3 {
            ui.client_w
        } else {
            (ui.client_w as i64 * (i as i64 + 1) / 4) as i32
        };
        let br = CreateSolidBrush(rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8));
        let rc = RECT {
            left,
            top: hero_h - bar_h,
            right,
            bottom: hero_h,
        };
        FillRect(hdc, &rc, br);
        DeleteObject(br);
    }

    // Icono de la aplicación.
    let isz = ui.s(84);
    DrawIconEx(
        hdc,
        ui.s(28),
        ui.s(32),
        ui.icon_header,
        isz,
        isz,
        0,
        null_mut(),
        DI_NORMAL,
    );

    SetBkMode(hdc, TRANSPARENT);
    let old = SelectObject(hdc, ui.font_title as HGDIOBJ);

    SetTextColor(hdc, rgb(248, 250, 252));
    let mut rc = RECT {
        left: ui.s(128),
        top: ui.s(28),
        right: ui.client_w - ui.s(24),
        bottom: ui.s(78),
    };
    DrawTextW(
        hdc,
        wide(APP_NAME).as_ptr(),
        -1,
        &mut rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );

    SelectObject(hdc, ui.font_sub as HGDIOBJ);
    SetTextColor(hdc, rgb(203, 213, 225));
    let mut rc = RECT {
        left: ui.s(130),
        top: ui.s(78),
        right: ui.client_w - ui.s(24),
        bottom: ui.s(102),
    };
    DrawTextW(
        hdc,
        wide(&format!(
            "Widget de rendimiento para Windows 11 · versión {VERSION}"
        ))
        .as_ptr(),
        -1,
        &mut rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );

    SelectObject(hdc, ui.font_tech as HGDIOBJ);
    SetTextColor(hdc, rgb(125, 211, 252));
    let mut rc = RECT {
        left: ui.s(130),
        top: ui.s(103),
        right: ui.client_w - ui.s(24),
        bottom: ui.s(124),
    };
    DrawTextW(
        hdc,
        wide("Rust · Win32 · GDI+ · PDH · IP Helper").as_ptr(),
        -1,
        &mut rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );

    SelectObject(hdc, old);
}

unsafe fn set_busy(ui: &UiState, busy: bool) {
    let enable = !busy;
    EnableWindow(ui.btn_install, enable as BOOL);
    EnableWindow(ui.btn_close, enable as BOOL);
    EnableWindow(ui.btn_uninstall, (enable && ui.installed) as BOOL);
    EnableWindow(ui.check_auto, enable as BOOL);
    EnableWindow(ui.check_desktop, enable as BOOL);
    EnableWindow(ui.check_run, enable as BOOL);
    UpdateWindow(ui.hwnd);
}

unsafe fn on_install(ui: &mut UiState) {
    let opts = InstallOpts {
        autostart: SendMessageW(ui.check_auto, BM_GETCHECK, 0, 0) as usize == BST_CHECKED,
        desktop: SendMessageW(ui.check_desktop, BM_GETCHECK, 0, 0) as usize == BST_CHECKED,
        run: SendMessageW(ui.check_run, BM_GETCHECK, 0, 0) as usize == BST_CHECKED,
    };
    set_busy(ui, true);
    let res = do_install(&opts);
    if res.is_ok() && opts.run {
        // El widget ya se está ejecutando; se cierra el instalador.
        let _ = DestroyWindow(ui.hwnd);
        return;
    }
    set_busy(ui, false);
    match res {
        Ok(()) => {
            message_box(
                ui.hwnd,
                &format!("Rendimiento {VERSION} se ha instalado correctamente."),
                "Instalación completada",
                MB_OK | MB_ICONINFORMATION,
            );
            ui.installed = true;
            refresh_installed_ui(ui);
        }
        Err(e) => {
            message_box(
                ui.hwnd,
                &format!("No se pudo completar la instalación:\n\n{e}"),
                "Error de instalación",
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

unsafe fn on_uninstall(ui: &mut UiState) {
    if !ui.installed {
        return;
    }
    let Some(purge) = confirm_uninstall(ui.hwnd) else {
        return;
    };
    match stage_uninstall(purge, false) {
        Ok(_) => {
            let _ = DestroyWindow(ui.hwnd);
        }
        Err(e) => {
            message_box(
                ui.hwnd,
                &format!("No se pudo iniciar la desinstalación:\n\n{e}"),
                "Error de desinstalación",
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = core::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !hdc.is_null() {
                if let Some(ui) = ui_mut() {
                    paint_header(hdc, ui);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            if let Some(ui) = ui_mut() {
                let hdc = wparam as HDC;
                SetBkMode(hdc, TRANSPARENT);
                if msg == WM_CTLCOLORSTATIC {
                    let ctrl = lparam as HWND;
                    let gray = ctrl == ui.lbl_desc2
                        || ctrl == ui.lbl_dest_caption
                        || ctrl == ui.lbl_status;
                    SetTextColor(
                        hdc,
                        if gray {
                            rgb(100, 116, 139)
                        } else {
                            rgb(30, 41, 59)
                        },
                    );
                }
                ui.brush_white as LRESULT
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            let code = ((wparam >> 16) & 0xFFFF) as u16;
            if code == BN_CLICKED {
                match id {
                    ID_INSTALL => {
                        if let Some(ui) = ui_mut() {
                            on_install(ui);
                        }
                    }
                    ID_UNINSTALL => {
                        if let Some(ui) = ui_mut() {
                            on_uninstall(ui);
                        }
                    }
                    ID_CLOSE => {
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn run_ui() -> i32 {
    let hinst = GetModuleHandleW(null());
    let class_w = wide(CLASS_NAME);
    let cursor = LoadCursorW(null_mut(), IDC_ARROW as *const u16);
    let wc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: null_mut(),
        hCursor: cursor,
        hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
        lpszMenuName: null(),
        lpszClassName: class_w.as_ptr(),
        hIconSm: null_mut(),
    };
    let _ = RegisterClassExW(&wc);

    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let title = wide(WINDOW_TITLE);
    // Se crea al tamaño lógico y, ya con la ventana creada, se ajusta al DPI
    // real del monitor (con PerMonitorV2, GetDpiForSystem devuelve 96).
    let init_w = LOGICAL_W;
    let init_h = LOGICAL_H;
    let hwnd = CreateWindowExW(
        0,
        class_w.as_ptr(),
        title.as_ptr(),
        style,
        0,
        0,
        init_w,
        init_h,
        null_mut(),
        null_mut(),
        hinst,
        null_mut(),
    );
    if hwnd.is_null() {
        return 1;
    }

    let mut dpi = GetDpiForWindow(hwnd) as i32;
    if dpi < 96 {
        dpi = 96;
    }
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: (LOGICAL_W as f32 * dpi as f32 / 96.0).round() as i32,
        bottom: (LOGICAL_H as f32 * dpi as f32 / 96.0).round() as i32,
    };
    let _ = AdjustWindowRectExForDpi(&mut rc, style, 0, 0, dpi as u32);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
    let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
    let _ = SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);

    let ptr = Box::into_raw(Box::new(build_ui(hwnd)));
    *UI_STATE.0.get() = ptr;
    ShowWindow(hwnd, SW_SHOW);
    UpdateWindow(hwnd);

    let mut msg: MSG = core::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if IsDialogMessageW(hwnd, &mut msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    *UI_STATE.0.get() = null_mut();
    drop(Box::from_raw(ptr));
    0
}

// ---------------------------------------------------------------------------
// Entrada
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a.eq_ignore_ascii_case(flag));
    let silent = has("--silent") || has("-s") || has("/s");

    // Fase 2 de la desinstalación: se ejecuta desde la copia temporal.
    if has("--uninstall-run") {
        if let Some(pid) = args
            .iter()
            .find_map(|a| a.strip_prefix("--wait-pid=").and_then(|v| v.parse::<u32>().ok()))
        {
            wait_for_pid(pid, 10000);
        }
        let purge = has("--purge-config");
        let res = perform_uninstall(purge);
        if !silent {
            let (text, flags) = match &res {
                Ok(()) => (
                    format!(
                        "Rendimiento se ha desinstalado correctamente.\n\n{}",
                        if purge {
                            "También se ha eliminado la configuración."
                        } else {
                            "La configuración (posición y opacidad) se ha conservado."
                        }
                    ),
                    MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
                ),
                Err(e) => (
                    format!("La desinstalación terminó con problemas:\n\n{e}"),
                    MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
                ),
            };
            let t = wide(&text);
            let c = wide("Desinstalar Rendimiento");
            unsafe { MessageBoxW(null_mut(), t.as_ptr(), c.as_ptr(), flags) };
        }
        if let Ok(exe) = std::env::current_exe() {
            self_delete(&exe);
        }
        process::exit(if res.is_ok() { 0 } else { 1 });
    }

    // Desinstalación solicitada desde Configuración o línea de comandos.
    if has("--uninstall") {
        let purge = has("--purge-config");
        if silent {
            let code = match stage_uninstall(purge, true) {
                Ok(pid) => {
                    wait_for_pid(pid, 30000);
                    0
                }
                Err(_) => 1,
            };
            process::exit(code);
        }
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        if let Some(purge) = confirm_uninstall(null_mut()) {
            if let Err(e) = stage_uninstall(purge, false) {
                message_box(
                    null_mut(),
                    &format!("No se pudo iniciar la desinstalación:\n\n{e}"),
                    "Desinstalar Rendimiento",
                    MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
                );
                process::exit(1);
            }
        }
        process::exit(0);
    }

    // Instalación silenciosa.
    if silent {
        let opts = InstallOpts {
            autostart: !has("--no-autostart"),
            desktop: !has("--no-desktop"),
            run: !has("--no-run"),
        };
        process::exit(match do_install(&opts) {
            Ok(()) => 0,
            Err(_) => 1,
        });
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let code = unsafe { run_ui() };
    process::exit(code);
}
