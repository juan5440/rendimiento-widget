// SPDX-License-Identifier: MIT
//! Widget de rendimiento para Windows 11.
//!
//! - Ventana emergente por capas (`WS_EX_LAYERED`), sin foco, oculta de la barra
//!   de tareas y siempre encima (opcional).
//! - Sin bucle de render continuo: se muestrea 1 vez por segundo y la animación
//!   solo corre durante ~0,3 s cuando cambia algún valor.
//! - Sin dependencias externas: solo la API de Windows.

#![windows_subsystem = "windows"]

mod autostart;
mod config;
mod ffi;
mod gdiplus;
mod metrics;
mod render;

use std::cell::UnsafeCell;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::time::Instant;

use config::{Config, OPACITY_MAX, OPACITY_MIN};
use ffi::*;
use metrics::{Sample, Sampler};
use render::{Frame, GdiplusGuard, Renderer};

const TIMER_SAMPLE: usize = 1;
const TIMER_ANIM: usize = 2;
const HOTKEY_CLICK_THROUGH: i32 = 1;
const HOTKEY_CLICK_THROUGH_ALT: i32 = 2;

const CLASS_NAME: &str = "RendimientoWidgetClass";
const WINDOW_TITLE: &str = "Rendimiento";

// Comandos del menú contextual.
const IDM_TOPMOST: u32 = 1;
const IDM_CLICK_THROUGH: u32 = 2;
const IDM_AUTOSTART: u32 = 3;
const IDM_OPACITY_UP: u32 = 4;
const IDM_OPACITY_DOWN: u32 = 5;
const IDM_RESET_POS: u32 = 6;
const IDM_EXIT: u32 = 7;
const IDM_OPACITY_FINE_UP: u32 = 8;
const IDM_OPACITY_FINE_DOWN: u32 = 9;
/// Los comandos `IDM_OPACITY_PRESET_BASE + i` fijan `OPACITY_PRESETS[i]` %.
const IDM_OPACITY_PRESET_BASE: u32 = 100;
/// Valores predefinidos de opacidad (en %), de más opaco a más transparente.
const OPACITY_PRESETS: [i32; 14] = [100, 95, 90, 85, 80, 75, 70, 65, 60, 55, 50, 45, 40, 35];

/// Duración de la transición animada entre dos muestras (segundos).
const ANIM_DURATION: f32 = 0.25;
/// Intervalo del temporizador de animación (ms). Solo activo mientras anima.
/// 45 ms ≈ 6 fotogramas por transición (suficiente para un ease-out suave).
const ANIM_INTERVAL_MS: u32 = 45;
/// Periodo de muestreo (ms).
const SAMPLE_INTERVAL_MS: u32 = 1000;

// ---------------------------------------------------------------------------
// Estado global (un único hilo, ventana única)
// ---------------------------------------------------------------------------

struct StateCell(UnsafeCell<*mut App>);
unsafe impl Sync for StateCell {}
static STATE: StateCell = StateCell(UnsafeCell::new(null_mut()));

#[inline]
fn state_ptr() -> *mut App {
    unsafe { *STATE.0.get() }
}

#[inline]
fn set_state(p: *mut App) {
    unsafe {
        *STATE.0.get() = p;
    }
}

/// Copia `s` a un búfer UTF-16 de tamaño fijo, rellenando con ceros el resto.
fn fill_utf16(dst: &mut [u16], s: &str) {
    dst.fill(0);
    for (slot, ch) in dst.iter_mut().zip(s.encode_utf16()) {
        *slot = ch;
    }
}

/// Mensaje que difunde el Explorador cuando se reinicia (para reponer el
/// icono de la bandeja).
fn taskbar_created_msg() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe {
        let name = wide("TaskbarCreated");
        RegisterWindowMessageW(name.as_ptr())
    })
}

/// Icono de la aplicación (recurso `1` del ejecutable, incrustado en la
/// compilación de publicación). Si no existe, se usa el icono genérico.
fn app_icon(small: bool) -> HICON {
    unsafe {
        let instance = GetModuleHandleW(null());
        let (cx, cy) = if small {
            (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON))
        } else {
            (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON))
        };
        // rcedit incrusta el grupo de iconos con identificador 0; se prueban
        // también 0 y 1 por si el recurso se numeró de otra forma.
        for id in [0usize, 1usize] {
            let icon = LoadImageW(
                instance,
                id as *const u16,
                IMAGE_ICON,
                cx,
                cy,
                LR_DEFAULTCOLOR,
            );
            if !icon.is_null() {
                return icon as HICON;
            }
        }
        LoadIconW(null_mut(), IDI_APPLICATION as *const u16)
    }
}

/// Referencia al estado. Solo debe usarse cuando `state_ptr()` no es nulo.
#[inline]
fn state() -> &'static mut App {
    unsafe { &mut *state_ptr() }
}

// ---------------------------------------------------------------------------
// Valores mostrados y animación
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Disp {
    cpu: f32,
    ram_pct: f32,
    ram_used: f32,
    gpu: f32,
    net_up: f64,
    net_down: f64,
}

impl Disp {
    fn zero() -> Self {
        Self {
            cpu: 0.0,
            ram_pct: 0.0,
            ram_used: 0.0,
            gpu: 0.0,
            net_up: 0.0,
            net_down: 0.0,
        }
    }

    fn from_sample(s: &Sample) -> Self {
        Self {
            cpu: s.cpu_pct,
            ram_pct: s.ram_pct,
            ram_used: s.ram_used as f32,
            gpu: s.gpu_pct.unwrap_or(0.0),
            net_up: s.net_up,
            net_down: s.net_down,
        }
    }

    /// Interpolación de los elementos que se animan. La red no se interpola:
    /// muestra ya el valor nuevo para que las cifras no "bailen".
    fn lerp(from: &Disp, to: &Disp, t: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Self {
            cpu: l(from.cpu, to.cpu),
            ram_pct: l(from.ram_pct, to.ram_pct),
            ram_used: l(from.ram_used, to.ram_used),
            gpu: l(from.gpu, to.gpu),
            net_up: to.net_up,
            net_down: to.net_down,
        }
    }
}

/// Lo que realmente se ve en pantalla para un conjunto de valores. Se usa
/// para no redibujar ni animar cuando el cambio no afecta a ningún dígito.
#[derive(Clone, PartialEq, Eq)]
struct Visual {
    cpu: i32,
    ram: i32,
    ram_tenths: i64,
    /// -1 cuando el equipo no expone el contador de GPU.
    gpu: i32,
    net_up: String,
    net_down: String,
    battery: Option<(i32, bool)>,
}

impl Visual {
    fn from_state(d: &Disp, s: &Sample) -> Self {
        const GB: f64 = 1024.0 * 1024.0 * 1024.0;
        Self {
            cpu: d.cpu.round() as i32,
            ram: d.ram_pct.round() as i32,
            ram_tenths: (d.ram_used as f64 / GB * 10.0).round() as i64,
            gpu: if s.gpu_pct.is_some() {
                d.gpu.round() as i32
            } else {
                -1
            },
            net_up: render::fmt_rate(d.net_up),
            net_down: render::fmt_rate(d.net_down),
            battery: s.battery.map(|b| (b.percent.round() as i32, b.charging)),
        }
    }

    /// Parte que se anima (anillo, barras y subtexto de memoria).
    fn animated(&self) -> (i32, i32, i64, i32) {
        (self.cpu, self.ram, self.ram_tenths, self.gpu)
    }
}

struct Anim {
    from: Disp,
    to: Disp,
    start: Instant,
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

struct App {
    hwnd: HWND,
    renderer: Renderer,
    sampler: Sampler,
    config: Config,
    sample: Sample,
    disp: Disp,
    target: Disp,
    /// Último estado visible (lo que hay pintado o se está animando hacia).
    shown: Option<Visual>,
    anim: Option<Anim>,
    anim_timer_on: bool,
    click_through: bool,
    /// Si el atajo principal (Ctrl+Alt+L) quedó registrado de verdad.
    hotkey_primary: bool,
    /// Si el atajo alternativo (Ctrl+Alt+Mayús+L) quedó registrado.
    hotkey_alt: bool,
    /// Si el icono de la bandeja del sistema está puesto.
    tray_added: bool,
    /// Gancho global de ratón para detectar el clic derecho sobre el widget
    /// cuando el «clic a través» está activo.
    mouse_hook: HHOOK,
    /// Si hay un clic derecho propio pendiente de tragar (soltar botón).
    swallow_right_up: bool,
}

impl App {
    unsafe fn new(hwnd: HWND) -> Self {
        let mut dpi = GetDpiForWindow(hwnd);
        if dpi == 0 {
            dpi = GetDpiForSystem();
        }
        if dpi < 48 {
            dpi = 96;
        }
        let renderer = Renderer::new(hwnd, dpi).expect("no se pudo crear la superficie de dibujo");
        Self {
            hwnd,
            renderer,
            sampler: Sampler::new(),
            config: Config::load(),
            sample: Sample::default(),
            disp: Disp::zero(),
            target: Disp::zero(),
            shown: None,
            anim: None,
            anim_timer_on: false,
            click_through: false,
            hotkey_primary: false,
            hotkey_alt: false,
            tray_added: false,
            mouse_hook: null_mut(),
            swallow_right_up: false,
        }
    }

    unsafe fn window_size(&self) -> (i32, i32) {
        render::window_pixels(self.renderer.scale)
    }

    unsafe fn default_position(&self, w: i32, _h: i32) -> (i32, i32) {
        let wa = work_area();
        let margin = (14.0 * self.renderer.scale).round() as i32;
        (wa.right - w - margin, wa.top + margin)
    }

    unsafe fn initial_position(&self, w: i32, h: i32) -> (i32, i32) {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if let (Some(cx), Some(cy)) = (self.config.x, self.config.y) {
            // Debe quedar una parte visible suficiente para poder agarrarlo.
            let vis_x = cx + w > vx + 80 && cx < vx + vw - 80;
            let vis_y = cy + h > vy + 40 && cy < vy + vh - 40;
            if vis_x && vis_y {
                return (cx, cy);
            }
        }
        self.default_position(w, h)
    }

    /// Se llama una vez creada la ventana (aún invisible).
    unsafe fn post_create(&mut self) {
        let (w, h) = self.window_size();
        let (x, y) = self.initial_position(w, h);
        SetWindowPos(
            self.hwnd,
            null_mut(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );

        // Atajos globales para activar/desactivar el modo "clic a través".
        // Si otro programa ya tiene Ctrl+Alt+L, se usa el alternativo
        // Ctrl+Alt+Mayús+L (y el menú lo indica).
        self.hotkey_primary = RegisterHotKey(
            self.hwnd,
            HOTKEY_CLICK_THROUGH,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            b'L' as u32,
        ) != 0;
        self.hotkey_alt = RegisterHotKey(
            self.hwnd,
            HOTKEY_CLICK_THROUGH_ALT,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            b'L' as u32,
        ) != 0;

        // Primera muestra: se pinta sin animación para que aparezca de inmediato.
        let s = self.sampler.sample();
        self.apply_sample(s, true);

        SetTimer(self.hwnd, TIMER_SAMPLE, SAMPLE_INTERVAL_MS, None);

        if !self.config.topmost {
            self.apply_topmost();
        }
        ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        self.add_tray();

        // Gancho de ratón: permite abrir el menú contextual con clic derecho
        // sobre el widget incluso en modo «clic a través».
        self.mouse_hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_hook_proc),
            GetModuleHandleW(null()),
            0,
        );
    }

    unsafe fn apply_sample(&mut self, s: Sample, first: bool) {
        self.sample = s;
        let target = Disp::from_sample(&s);
        self.target = target;
        let tv = Visual::from_state(&target, &s);

        if first {
            self.disp = target;
            self.shown = Some(tv);
            self.anim = None;
            self.stop_anim_timer();
            self.redraw();
            return;
        }

        if self.shown.as_ref() == Some(&tv) {
            // Nada visible ha cambiado: ni animación ni repintado.
            self.disp = target;
            return;
        }

        // Solo se anima si cambia algo que se mueve (anillo, barras, subtexto).
        // Un cambio únicamente en las cifras de red se pinta de una vez.
        let animate = match &self.shown {
            Some(prev) => prev.animated() != tv.animated(),
            None => true,
        };
        if animate {
            self.anim = Some(Anim {
                from: self.disp,
                to: target,
                start: Instant::now(),
            });
            self.shown = Some(tv);
            self.ensure_anim_timer();
        } else {
            self.anim = None;
            self.stop_anim_timer();
            self.disp = target;
            self.shown = Some(tv);
            self.redraw();
        }
    }

    unsafe fn on_sample_tick(&mut self) {
        let s = self.sampler.sample();
        self.apply_sample(s, false);
    }

    unsafe fn on_anim_tick(&mut self) {
        let Some(anim) = self.anim.take() else {
            self.stop_anim_timer();
            return;
        };
        let t = anim.start.elapsed().as_secs_f32() / ANIM_DURATION;
        if t >= 1.0 {
            self.disp = anim.to;
            self.stop_anim_timer();
        } else {
            // Suavizado ease-out cúbico.
            let e = 1.0 - (1.0 - t).powi(3);
            self.disp = Disp::lerp(&anim.from, &anim.to, e);
            self.anim = Some(anim);
        }
        self.redraw();
    }

    unsafe fn ensure_anim_timer(&mut self) {
        if !self.anim_timer_on {
            SetTimer(self.hwnd, TIMER_ANIM, ANIM_INTERVAL_MS, None);
            self.anim_timer_on = true;
        }
    }

    unsafe fn stop_anim_timer(&mut self) {
        if self.anim_timer_on {
            KillTimer(self.hwnd, TIMER_ANIM);
            self.anim_timer_on = false;
        }
    }

    unsafe fn redraw(&mut self) {
        let d = self.disp;
        let frame = Frame {
            cpu: d.cpu,
            ram_pct: d.ram_pct,
            ram_used: d.ram_used.round().max(0.0) as u64,
            ram_total: self.sample.ram_total,
            gpu: if self.sample.gpu_pct.is_some() {
                Some(d.gpu)
            } else {
                None
            },
            net_up: d.net_up.max(0.0),
            net_down: d.net_down.max(0.0),
            battery: self.sample.battery,
            opacity: self.config.opacity,
        };
        self.renderer.draw(&frame);
        self.renderer.present();
    }

    // --- Acciones ---------------------------------------------------------

    unsafe fn apply_topmost(&self) {
        let after = if self.config.topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        SetWindowPos(
            self.hwnd,
            after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }

    // --- Icono en la bandeja del sistema ----------------------------------

    unsafe fn tray_data(&self, flags: u32) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = core::mem::zeroed();
        nid.cbSize = core::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = flags;
        nid.uCallbackMessage = WM_TRAY;
        if flags & NIF_ICON != 0 {
            nid.hIcon = app_icon(true);
        }
        if flags & NIF_TIP != 0 {
            fill_utf16(&mut nid.szTip, "Rendimiento — CPU, RAM, GPU, red y batería");
        }
        nid
    }

    unsafe fn add_tray(&mut self) {
        let nid = self.tray_data(NIF_MESSAGE | NIF_ICON | NIF_TIP);
        self.tray_added = Shell_NotifyIconW(NIM_ADD, &nid) != 0;
    }

    unsafe fn remove_tray(&mut self) {
        if self.tray_added {
            let nid = self.tray_data(0);
            Shell_NotifyIconW(NIM_DELETE, &nid);
            self.tray_added = false;
        }
    }

    /// Globo de aviso al activar «clic a través»: recuerda cómo recuperarlo.
    unsafe fn tray_hint(&self) {
        if !self.tray_added {
            return;
        }
        let mut nid = self.tray_data(NIF_INFO);
        nid.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
        fill_utf16(&mut nid.szInfoTitle, "Rendimiento");
        fill_utf16(
            &mut nid.szInfo,
            "Modo «clic a través» activado. Para recuperar el widget: haz clic derecho sobre él (o pulsa Ctrl+Alt+L / doble clic en este icono).",
        );
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe fn toggle_click_through(&mut self) {
        self.click_through = !self.click_through;
        let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
        let new_ex = if self.click_through {
            ex | WS_EX_TRANSPARENT as isize
        } else {
            ex & !(WS_EX_TRANSPARENT as isize)
        };
        SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, new_ex);
        SetWindowPos(
            self.hwnd,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        if self.click_through {
            self.tray_hint();
        }
    }

    /// Quita el modo «clic a través» y trae el widget al frente. Se llama
    /// cuando el usuario vuelve a abrir Rendimiento.exe con el widget ya en
    /// marcha: así siempre hay una forma sencilla de recuperarlo.
    unsafe fn recover(&mut self) {
        if self.click_through {
            self.toggle_click_through();
        }
        self.apply_topmost();
        self.ensure_visible();
        self.redraw();
    }

    /// Fija la opacidad (0,35–1,00), la guarda y repinta de inmediato.
    unsafe fn set_opacity(&mut self, value: f32) {
        self.config.opacity = value.clamp(OPACITY_MIN, OPACITY_MAX);
        self.config.save();
        // Repintar de inmediato con los valores actuales (sin reiniciar animación).
        self.redraw();
    }

    /// Suma `delta` a la opacidad redondeando a pasos de 1 %.
    unsafe fn nudge_opacity(&mut self, delta: f32) {
        let target = ((self.config.opacity + delta) * 100.0).round() / 100.0;
        self.set_opacity(target);
    }

    unsafe fn save_position(&mut self) {
        let mut r = RECT::default();
        if GetWindowRect(self.hwnd, &mut r) != 0 {
            self.config.x = Some(r.left);
            self.config.y = Some(r.top);
            self.config.save();
        }
    }

    unsafe fn ensure_visible(&mut self) {
        let mut r = RECT::default();
        if GetWindowRect(self.hwnd, &mut r) == 0 {
            return;
        }
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let visible = r.left + w > vx + 80
            && r.left < vx + vw - 80
            && r.top + h > vy + 40
            && r.top < vy + vh - 40;
        if !visible {
            let (x, y) = self.default_position(w, h);
            SetWindowPos(
                self.hwnd,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            self.config.x = Some(x);
            self.config.y = Some(y);
            self.config.save();
        }
    }

    unsafe fn on_dpi_changed(&mut self, wparam: WPARAM, lparam: LPARAM) {
        let new_dpi = ((wparam >> 16) & 0xFFFF) as u32;
        if new_dpi == 0 {
            return;
        }
        match Renderer::new(self.hwnd, new_dpi) {
            Some(r) => self.renderer = r,
            None => return,
        }
        if lparam != 0 {
            let s = &*(lparam as *const RECT);
            SetWindowPos(
                self.hwnd,
                null_mut(),
                s.left,
                s.top,
                s.right - s.left,
                s.bottom - s.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            self.config.x = Some(s.left);
            self.config.y = Some(s.top);
            self.config.save();
        } else {
            let (w, h) = self.window_size();
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                w,
                h,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        // Terminar cualquier animación en curso y repintar a la nueva escala.
        self.anim = None;
        self.stop_anim_timer();
        self.disp = self.target;
        self.redraw();
    }

    unsafe fn command(&mut self, cmd: u32) {
        match cmd {
            IDM_TOPMOST => {
                self.config.topmost = !self.config.topmost;
                self.apply_topmost();
                self.config.save();
            }
            IDM_CLICK_THROUGH => self.toggle_click_through(),
            IDM_AUTOSTART => {
                let enable = !autostart::is_enabled();
                let _ = autostart::set_enabled(enable);
            }
            IDM_OPACITY_UP => self.nudge_opacity(0.05),
            IDM_OPACITY_DOWN => self.nudge_opacity(-0.05),
            IDM_OPACITY_FINE_UP => self.nudge_opacity(0.01),
            IDM_OPACITY_FINE_DOWN => self.nudge_opacity(-0.01),
            c if c >= IDM_OPACITY_PRESET_BASE
                && ((c - IDM_OPACITY_PRESET_BASE) as usize) < OPACITY_PRESETS.len() =>
            {
                let pct = OPACITY_PRESETS[(c - IDM_OPACITY_PRESET_BASE) as usize];
                self.set_opacity(pct as f32 / 100.0);
            }
            IDM_RESET_POS => {
                let (w, h) = self.window_size();
                let (x, y) = self.default_position(w, h);
                SetWindowPos(
                    self.hwnd,
                    null_mut(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                self.config.x = Some(x);
                self.config.y = Some(y);
                self.config.save();
            }
            IDM_EXIT => {
                DestroyWindow(self.hwnd);
            }
            _ => {}
        }
    }

    /// Detiene temporizadores y atajos antes de que la ventana se destruya.
    unsafe fn shutdown(&mut self) {
        self.stop_anim_timer();
        KillTimer(self.hwnd, TIMER_SAMPLE);
        self.remove_tray();
        if !self.mouse_hook.is_null() {
            UnhookWindowsHookEx(self.mouse_hook);
            self.mouse_hook = null_mut();
        }
        if self.hotkey_primary {
            UnregisterHotKey(self.hwnd, HOTKEY_CLICK_THROUGH);
        }
        if self.hotkey_alt {
            UnregisterHotKey(self.hwnd, HOTKEY_CLICK_THROUGH_ALT);
        }
        self.save_position();
    }
}

// ---------------------------------------------------------------------------
// Menú contextual
// ---------------------------------------------------------------------------

unsafe fn show_context_menu(hwnd: HWND) {
    let (topmost, click_through, hotkey_primary, hotkey_alt, opacity) = {
        let st = state();
        (
            st.config.topmost,
            st.click_through,
            st.hotkey_primary,
            st.hotkey_alt,
            st.config.opacity,
        )
    };
    let autostart_on = autostart::is_enabled();

    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let add = |flags: u32, id: u32, text: &str| {
        let w = wide(text);
        AppendMenuW(menu, flags, id as usize, w.as_ptr());
    };
    add(
        MF_STRING | if topmost { MF_CHECKED } else { 0 },
        IDM_TOPMOST,
        "Siempre encima",
    );
    let hotkey_hint = match (hotkey_primary, hotkey_alt) {
        (true, true) => "Ctrl+Alt+L / Ctrl+Alt+Mayús+L",
        (true, false) => "Ctrl+Alt+L",
        (false, true) => "Ctrl+Alt+Mayús+L",
        (false, false) => "atajo no disponible",
    };
    let click_label = if click_through {
        format!("Quitar «clic a través» (recuperar widget)   ({hotkey_hint})")
    } else {
        format!("Permitir clic a través   ({hotkey_hint})")
    };
    add(
        MF_STRING | if click_through { MF_CHECKED } else { 0 },
        IDM_CLICK_THROUGH,
        &click_label,
    );
    add(
        MF_STRING | if autostart_on { MF_CHECKED } else { 0 },
        IDM_AUTOSTART,
        "Iniciar con Windows",
    );
    add(MF_SEPARATOR, 0, "");
    let opacity_pct = (opacity * 100.0).round() as i32;
    add(
        MF_STRING | MF_GRAYED,
        0,
        &format!("Opacidad actual: {opacity_pct} %"),
    );
    add(MF_STRING, IDM_OPACITY_UP, "Más opaco   (+5 %)   - rueda ↑");
    add(
        MF_STRING,
        IDM_OPACITY_DOWN,
        "Más transparente   (-5 %)   - rueda ↓",
    );

    // Submenú: pasos finos de 1 % y valores predefinidos de 35 % a 100 %.
    let sub = CreatePopupMenu();
    if !sub.is_null() {
        let sub_add = |flags: u32, id: u32, text: &str| {
            let w = wide(text);
            AppendMenuW(sub, flags, id as usize, w.as_ptr());
        };
        sub_add(
            MF_STRING,
            IDM_OPACITY_FINE_UP,
            "Más opaco   (+1 %)   - Mayús + rueda ↑",
        );
        sub_add(
            MF_STRING,
            IDM_OPACITY_FINE_DOWN,
            "Más transparente   (-1 %)   - Mayús + rueda ↓",
        );
        sub_add(MF_SEPARATOR, 0, "");
        for (i, &p) in OPACITY_PRESETS.iter().enumerate() {
            let flags = MF_STRING | if p == opacity_pct { MF_CHECKED } else { 0 };
            sub_add(flags, IDM_OPACITY_PRESET_BASE + i as u32, &format!("{p} %"));
        }
        let w = wide("Ajuste fino y valores (35 % a 100 %)");
        AppendMenuW(menu, MF_POPUP, sub as usize, w.as_ptr());
    }

    add(MF_STRING, IDM_RESET_POS, "Restablecer posición");
    add(MF_SEPARATOR, 0, "");
    add(MF_STRING, IDM_EXIT, "Salir");

    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenuEx(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_TOPALIGN | TPM_LEFTALIGN,
        pt.x,
        pt.y,
        hwnd,
        null(),
    );
    // Recomendado por Microsoft tras un menú contextual.
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);

    if cmd != 0 && !state_ptr().is_null() {
        state().command(cmd as u32);
    }
}

// ---------------------------------------------------------------------------
// Gancho global de ratón: clic derecho sobre el widget con «clic a través»
// ---------------------------------------------------------------------------

/// `true` si el punto (píxeles físicos) cae dentro de la ventana.
unsafe fn point_in_window(hwnd: HWND, pt: POINT) -> bool {
    let mut r = RECT::default();
    if GetWindowRect(hwnd, &mut r) == 0 {
        return false;
    }
    pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom
}

/// Con el «clic a través» activo la ventana no recibe ningún clic, así que el
/// botón derecho se detecta aquí: si se pulsa sobre el widget se traga ese
/// clic (para que no lo reciba la ventana de debajo) y se pide abrir el menú,
/// que además quita el modo «clic a través». El resto de clics pasan de largo.
unsafe extern "system" fn mouse_hook_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION && lparam != 0 && !state_ptr().is_null() {
        let msg = wparam as u32;
        if msg == WM_RBUTTONDOWN || msg == WM_RBUTTONUP {
            let st = state();
            if st.click_through || st.swallow_right_up {
                if msg == WM_RBUTTONDOWN {
                    let info = &*(lparam as *const MSLLHOOKSTRUCT);
                    if st.click_through && point_in_window(st.hwnd, info.pt) {
                        st.swallow_right_up = true;
                        PostMessageW(st.hwnd, WM_WIDGET_MENU, 0, 0);
                        return 1;
                    }
                } else if st.swallow_right_up {
                    st.swallow_right_up = false;
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

// ---------------------------------------------------------------------------
// Procedimiento de ventana
// ---------------------------------------------------------------------------

unsafe extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let app = Box::new(App::new(hwnd));
            set_state(Box::into_raw(app));
            0
        }
        WM_TIMER => {
            if state_ptr().is_null() {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let st = state();
            match wparam {
                TIMER_SAMPLE => st.on_sample_tick(),
                TIMER_ANIM => st.on_anim_tick(),
                _ => {}
            }
            0
        }
        WM_HOTKEY => {
            if !state_ptr().is_null()
                && (wparam as i32 == HOTKEY_CLICK_THROUGH
                    || wparam as i32 == HOTKEY_CLICK_THROUGH_ALT)
            {
                state().toggle_click_through();
            }
            0
        }
        WM_RECOVER => {
            if !state_ptr().is_null() {
                state().recover();
            }
            0
        }
        WM_WIDGET_MENU => {
            if !state_ptr().is_null() {
                // Clic derecho sobre el widget en modo «clic a través»:
                // recuperarlo y mostrar el menú de configuración.
                if state().click_through {
                    state().toggle_click_through();
                }
                show_context_menu(hwnd);
            }
            0
        }
        WM_LBUTTONDOWN => {
            // Arrastrar la ventana con el botón izquierdo (sin activarla).
            if !state_ptr().is_null() && !state().click_through {
                ReleaseCapture();
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
            }
            0
        }
        WM_RBUTTONUP => {
            if !state_ptr().is_null() && !state().click_through {
                show_context_menu(hwnd);
            }
            0
        }
        WM_MOUSEWHEEL => {
            if !state_ptr().is_null() {
                let delta = ((wparam >> 16) as u16 as i16) as f32 / 120.0;
                if delta != 0.0 {
                    // Rueda sola: ±5 %; con Mayús pulsada: ±1 %.
                    let step = if (wparam as u32 & MK_SHIFT) != 0 {
                        0.01
                    } else {
                        0.05
                    };
                    state().nudge_opacity(delta * step);
                }
            }
            0
        }
        WM_EXITSIZEMOVE => {
            if !state_ptr().is_null() {
                state().save_position();
            }
            0
        }
        WM_DPICHANGED => {
            if !state_ptr().is_null() {
                state().on_dpi_changed(wparam, lparam);
            }
            0
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            if !state_ptr().is_null() {
                state().ensure_visible();
            }
            0
        }
        WM_TRAY => {
            if !state_ptr().is_null() {
                match lparam as u32 {
                    // Doble clic en el icono de la bandeja: recuperar el widget.
                    WM_LBUTTONDBLCLK => state().recover(),
                    // Clic derecho: el mismo menú contextual del widget.
                    WM_RBUTTONUP | WM_CONTEXTMENU => show_context_menu(hwnd),
                    _ => {}
                }
            }
            0
        }
        m if m == taskbar_created_msg() && m != 0 => {
            // El Explorador se reinició: volver a poner el icono de la bandeja.
            if !state_ptr().is_null() {
                state().add_tray();
            }
            0
        }
        WM_DESTROY => {
            if !state_ptr().is_null() {
                state().shutdown();
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------------------------------------------------------------------------
// Punto de entrada
// ---------------------------------------------------------------------------

unsafe fn run_message_loop() {
    let hinstance = GetModuleHandleW(null());
    let class_w = wide(CLASS_NAME);
    let wc = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: app_icon(false),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: class_w.as_ptr(),
        hIconSm: app_icon(true),
    };
    if RegisterClassExW(&wc) == 0 {
        return;
    }

    let title_w = wide(WINDOW_TITLE);
    let ex_style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
    let hwnd = CreateWindowExW(
        ex_style,
        class_w.as_ptr(),
        title_w.as_ptr(),
        WS_POPUP,
        0,
        0,
        100,
        100,
        null_mut(),
        null_mut(),
        hinstance,
        null_mut(),
    );
    if hwnd.is_null() {
        return;
    }

    // Ya existe el estado creado en WM_CREATE: colocar, pintar y mostrar.
    state().post_create();

    let mut msg: MSG = core::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    // Liberar el estado (destruye el renderer y cierra PDH) antes de apagar GDI+.
    let ptr = state_ptr();
    if !ptr.is_null() {
        set_state(null_mut());
        drop(Box::from_raw(ptr));
    }
}

fn main() {
    unsafe {
        // Si el widget ya está en marcha, no se abre una segunda copia: se le
        // pide que salga del modo «clic a través» y vuelva al frente.
        let class_w = wide(CLASS_NAME);
        let title_w = wide(WINDOW_TITLE);
        let existing = FindWindowW(class_w.as_ptr(), title_w.as_ptr());
        if !existing.is_null() {
            PostMessageW(existing, WM_RECOVER, 0, 0);
            return;
        }

        // Nitidez en pantallas con escalado (125 %, 150 %, ...).
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // GDI+ debe seguir vivo mientras exista el renderer.
        let Some(_gdiplus) = GdiplusGuard::new() else {
            return;
        };
        run_message_loop();
    }
}
