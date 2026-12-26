// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Rendimiento para Linux (X11): widget ligero y transparente de rendimiento
//! con menú contextual propio, sin GTK, Qt ni Electron.
//!
//! - Se dibuja por software con `tiny-skia` en una ventana ARGB de 32 bits
//!   ( requiere un compositor activo, como Cinnamon, Xfce, MATE o KDE).
//! - El menú contextual y el submenú de opacidad son ventanas emergentes
//!   propias; el icono de bandeja usa XEmbed.
//! - No usa atajos de teclado: toda la interacción es con el ratón.

mod autostart;
mod config;
mod menu;
mod metrics;
mod render;
mod tray;

use std::error::Error;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::protocol::shape::{self, ConnectionExt as ShapeExt};
use x11rb::protocol::xproto::{
    self, AtomEnum, ClipOrdering, ColormapAlloc, ConfigureWindowAux,
    ConnectionExt as XprotoExt, CreateGCAux, CreateWindowAux, EventMask, Gcontext, GrabMode, ImageFormat,
    KeyButMask, PropMode, Rectangle, Screen, StackMode, VisualClass, Window, WindowClass,
};
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as WrapperExt;
use x11rb::rust_connection::RustConnection;
use x11rb::{CURRENT_TIME, NONE};

use config::{Config, OPACITY_MAX, OPACITY_MIN};
use menu::{Action, Hit, MenuLayout, MenuModel};
use metrics::{Sample, Sampler};
use render::{Frame, Renderer};
use tray::Tray;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        UTF8_STRING,
        _NET_WM_NAME,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_UTILITY,
        _NET_WM_STATE,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_SKIP_TASKBAR,
        _NET_WM_STATE_SKIP_PAGER,
    }
}

type AppResult<T> = Result<T, Box<dyn Error>>;

enum Instance {
    Primary(Option<(UnixListener, PathBuf)>),
    AlreadyRunning,
}

fn socket_path() -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_dir())
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let uid = unsafe { libc::getuid() };
    Some(dir.join(format!("rendimiento-widget-{uid}.sock")))
}

/// Garantiza una sola instancia por usuario. La segunda instancia avisa a la
/// primera para que recupere el widget y abra el menú contextual.
fn acquire_instance() -> Instance {
    let Some(path) = socket_path() else {
        return Instance::Primary(None);
    };
    match UnixListener::bind(&path) {
        Ok(listener) => {
            let _ = listener.set_nonblocking(true);
            return Instance::Primary(Some((listener, path)));
        }
        Err(e) if e.kind() == ErrorKind::AddrInUse => {
            if let Ok(mut stream) = UnixStream::connect(&path) {
                let _ = stream.write_all(b"show\n");
                let _ = stream.flush();
                return Instance::AlreadyRunning;
            }
            // Socket huérfano de una instancia que ya no existe.
            let _ = fs::remove_file(&path);
            match UnixListener::bind(&path) {
                Ok(listener) => {
                    let _ = listener.set_nonblocking(true);
                    Instance::Primary(Some((listener, path)))
                }
                Err(_) => Instance::Primary(None),
            }
        }
        Err(_) => Instance::Primary(None),
    }
}

fn scale_from_system(conn: &RustConnection) -> f32 {
    if let Ok(v) = std::env::var("RENDIMIENTO_SCALE") {
        if let Ok(f) = v.trim().replace(',', ".").parse::<f32>() {
            if f.is_finite() {
                return f.clamp(0.6, 4.0);
            }
        }
    }
    let dpi = x11rb::resource_manager::new_from_default(conn)
        .ok()
        .and_then(|db| db.get_value::<f32>("Xft.dpi", "Xft.Dpi").ok().flatten())
        .filter(|dpi| dpi.is_finite() && (60.0..=480.0).contains(dpi));
    match dpi {
        Some(dpi) => (dpi / 96.0).clamp(0.75, 4.0),
        None => 1.0,
    }
}

fn find_argb_visual(screen: &Screen) -> Option<u32> {
    for depth in &screen.allowed_depths {
        if depth.depth == 32 {
            for visual in &depth.visuals {
                if visual.class == VisualClass::TRUE_COLOR {
                    return Some(visual.visual_id);
                }
            }
        }
    }
    None
}

fn default_position(screen_w: i32, _screen_h: i32, win_w: i32, _win_h: i32, scale: f32) -> (i32, i32) {
    let margin = (14.0 * scale).round() as i32;
    (screen_w - win_w - margin, margin)
}

fn initial_position(
    cfg: &Config,
    screen_w: i32,
    screen_h: i32,
    win_w: i32,
    win_h: i32,
    scale: f32,
) -> (i32, i32) {
    if let (Some(x), Some(y)) = (cfg.x, cfg.y) {
        let visible = x + win_w > 80 && x < screen_w - 80 && y + win_h > 40 && y < screen_h - 40;
        if visible {
            return (x, y);
        }
    }
    default_position(screen_w, screen_h, win_w, win_h, scale)
}

fn print_help() {
    println!(
        "Rendimiento {} — widget ligero de rendimiento para Linux (X11)\n\n\
         Uso: Rendimiento [OPCIÓN]\n\n\
         Sin opciones inicia el widget. Si ya está en marcha, recupera el widget\n\
         (quitando «clic a través» si estaba activo) y abre el menú contextual.\n\n\
         Opciones:\n\
         \x20 -h, --help     Muestra esta ayuda\n\
         \x20 -V, --version  Muestra la versión\n\n\
         Variables de entorno:\n\
         \x20 RENDIMIENTO_SCALE  Escala de la interfaz (por ejemplo 1, 1.25 o 2).\n\
         \x20                   Si no se indica, se usa Xft.dpi (o 1).",
        env!("CARGO_PKG_VERSION")
    );
}

struct MenuState {
    win: Window,
    gc: Gcontext,
    layout: MenuLayout,
    model: MenuModel,
    sub_open: bool,
    hover_main: Option<usize>,
    hover_sub: Option<usize>,
    anchor_x: i32,
    anchor_y: i32,
}

struct App {
    conn: RustConnection,
    atoms: Atoms,
    root: Window,
    screen_w: u16,
    screen_h: u16,
    depth: u8,
    visual: u32,
    cmap: u32,
    argb: bool,
    scale: f32,

    win: Window,
    win_gc: Gcontext,
    win_w: u16,
    win_h: u16,
    win_x: i16,
    win_y: i16,
    renderer: Renderer,

    config: Config,
    click_through: bool,
    dragging: Option<(i32, i32, i32, i32)>,

    sampler: Sampler,
    sample: Sample,
    next_metrics: Instant,
    next_raise: Instant,
    next_tray: Instant,

    menu: Option<MenuState>,
    tray: Tray,
    tray_screen_num: usize,
    tray_depth: u8,
    tray_visual: u32,
    listener: Option<(UnixListener, PathBuf)>,
    running: bool,
}

impl App {
    fn new(listener: Option<(UnixListener, PathBuf)>) -> AppResult<Self> {
        let (conn, screen_num) = RustConnection::connect(None)?;
        let atoms = Atoms::new(&conn)?.reply()?;
        let screen = conn.setup().roots[screen_num].clone();
        let root = screen.root;
        let screen_w = screen.width_in_pixels;
        let screen_h = screen.height_in_pixels;

        let scale = scale_from_system(&conn);
        let (win_w_i, win_h_i) = render::window_pixels(scale);
        let win_w = win_w_i as u16;
        let win_h = win_h_i as u16;

        let (depth, visual, cmap, argb) = if screen.root_depth == 32 {
            (32u8, screen.root_visual, NONE, true)
        } else if let Some(argb_visual) = find_argb_visual(&screen) {
            let cmap = conn.generate_id()?;
            conn.create_colormap(ColormapAlloc::NONE, cmap, root, argb_visual)?;
            (32u8, argb_visual, cmap, true)
        } else {
            (screen.root_depth, screen.root_visual, NONE, false)
        };

        let config = Config::load();
        let (win_x_i, win_y_i) = initial_position(
            &config,
            screen_w as i32,
            screen_h as i32,
            win_w_i,
            win_h_i,
            scale,
        );
        let win_x = win_x_i as i16;
        let win_y = win_y_i as i16;

        let renderer = Renderer::new(scale)
            .ok_or("No se pudo cargar una tipografía del sistema (instala DejaVu Sans o Liberation Sans).")?;

        let win = conn.generate_id()?;
        let win_gc: Gcontext = conn.generate_id()?;
        let mut aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .event_mask(
                EventMask::EXPOSURE
                    | EventMask::BUTTON_PRESS
                    | EventMask::BUTTON_RELEASE
                    | EventMask::POINTER_MOTION
                    | EventMask::STRUCTURE_NOTIFY,
            );
        if argb {
            aux = aux.colormap(cmap);
        }
        conn.create_window(
            depth,
            win,
            root,
            win_x,
            win_y,
            win_w,
            win_h,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &aux,
        )?;
        conn.create_gc(
            win_gc,
            win,
            &CreateGCAux::new().foreground(0).background(0).graphics_exposures(0),
        )?;
        let _ = conn.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Rendimiento",
        );
        let _ = conn.change_property8(
            PropMode::REPLACE,
            win,
            atoms._NET_WM_NAME,
            atoms.UTF8_STRING,
            b"Rendimiento",
        );
        let _ = conn.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"Rendimiento\0Rendimiento\0",
        );
        let _ = conn.change_property32(
            PropMode::REPLACE,
            win,
            atoms._NET_WM_WINDOW_TYPE,
            AtomEnum::ATOM,
            &[atoms._NET_WM_WINDOW_TYPE_UTILITY],
        );
        let _ = conn.change_property32(
            PropMode::REPLACE,
            win,
            atoms._NET_WM_STATE,
            AtomEnum::ATOM,
            &[
                atoms._NET_WM_STATE_ABOVE,
                atoms._NET_WM_STATE_SKIP_TASKBAR,
                atoms._NET_WM_STATE_SKIP_PAGER,
            ],
        );

        let tray = Tray::new(
            &conn,
            screen_num,
            root,
            screen.root_depth,
            screen.root_visual,
            scale,
        )?;

        let mut sampler = Sampler::new();
        let sample = sampler.sample();
        let now = Instant::now();

        let app = Self {
            conn,
            atoms,
            root,
            screen_w,
            screen_h,
            depth,
            visual,
            cmap,
            argb,
            scale,
            win,
            win_gc,
            win_w,
            win_h,
            win_x,
            win_y,
            renderer,
            config,
            click_through: false,
            dragging: None,
            sampler,
            sample,
            next_metrics: now + Duration::from_millis(280),
            next_raise: now + Duration::from_millis(1200),
            next_tray: now,
            menu: None,
            tray,
            tray_screen_num: screen_num,
            tray_depth: screen.root_depth,
            tray_visual: screen.root_visual,
            listener,
            running: true,
        };
        Ok(app)
    }

    fn opacity_pct(&self) -> i32 {
        ((self.config.opacity * 100.0).round() as i32).clamp(20, 100)
    }

    fn menu_model(&self) -> MenuModel {
        MenuModel {
            topmost: self.config.topmost,
            click_through: self.click_through,
            autostart: autostart::is_enabled(),
            opacity_pct: self.opacity_pct(),
        }
    }

    fn frame(&self) -> Frame {
        Frame {
            cpu: self.sample.cpu_pct,
            ram_pct: self.sample.ram_pct,
            ram_used: self.sample.ram_used,
            ram_total: self.sample.ram_total,
            gpu: self.sample.gpu_pct,
            net_up: self.sample.net_up,
            net_down: self.sample.net_down,
            battery: self.sample.battery,
            opacity: self.config.opacity,
        }
    }

    fn redraw_widget(&mut self) -> AppResult<()> {
        let frame = self.frame();
        let pm = self.renderer.render(&frame);
        let data = if self.argb {
            render::pixmap_to_x11(pm)
        } else {
            render::pixmap_to_x11_bgrx(pm)
        };
        self.conn.put_image(
            ImageFormat::Z_PIXMAP,
            self.win,
            self.win_gc,
            self.win_w,
            self.win_h,
            0,
            0,
            0,
            self.depth,
            &data,
        )?;
        self.conn.flush()?;
        Ok(())
    }

    fn set_opacity_pct(&mut self, pct: i32) -> AppResult<()> {
        let pct = pct.clamp(20, 100);
        let value = (pct as f32 / 100.0).clamp(OPACITY_MIN, OPACITY_MAX);
        if (self.config.opacity - value).abs() > 0.0005 {
            self.config.opacity = value;
            self.config.save();
            self.redraw_widget()?;
        }
        Ok(())
    }

    fn set_click_through(&mut self, enable: bool) -> AppResult<()> {
        if self.click_through == enable {
            return Ok(());
        }
        if enable && self.conn.extension_information(shape::X11_EXTENSION_NAME)?.is_none() {
            eprintln!(
                "Rendimiento: el servidor X no ofrece la extensión SHAPE; no se puede activar «clic a través»."
            );
            return Ok(());
        }
        if enable {
            self.conn.shape_rectangles(
                shape::SO::SET,
                shape::SK::INPUT,
                ClipOrdering::UNSORTED,
                self.win,
                0,
                0,
                &[],
            )?;
        } else {
            let rect = Rectangle {
                x: 0,
                y: 0,
                width: self.win_w,
                height: self.win_h,
            };
            self.conn.shape_rectangles(
                shape::SO::SET,
                shape::SK::INPUT,
                ClipOrdering::UNSORTED,
                self.win,
                0,
                0,
                &[rect],
            )?;
        }
        self.click_through = enable;
        self.conn.flush()?;
        Ok(())
    }

    fn raise_widget(&self) -> AppResult<()> {
        self.conn.configure_window(
            self.win,
            &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
        )?;
        self.conn.flush()?;
        Ok(())
    }

    fn move_widget(&mut self, x: i32, y: i32) -> AppResult<()> {
        let max_x = (self.screen_w as i32 - self.win_w as i32).max(0);
        let max_y = (self.screen_h as i32 - self.win_h as i32).max(0);
        let x = x.clamp(0, max_x) as i16;
        let y = y.clamp(0, max_y) as i16;
        if x == self.win_x && y == self.win_y {
            return Ok(());
        }
        self.win_x = x;
        self.win_y = y;
        self.conn.configure_window(
            self.win,
            &ConfigureWindowAux::new().x(x as i32).y(y as i32),
        )?;
        self.conn.flush()?;
        Ok(())
    }

    fn save_position(&mut self) {
        self.config.x = Some(self.win_x as i32);
        self.config.y = Some(self.win_y as i32);
        self.config.save();
    }

    fn reset_position(&mut self) -> AppResult<()> {
        let (x, y) = default_position(
            self.screen_w as i32,
            self.screen_h as i32,
            self.win_w as i32,
            self.win_h as i32,
            self.scale,
        );
        let x = x.clamp(0, (self.screen_w as i32 - self.win_w as i32).max(0)) as i16;
        let y = y.clamp(0, (self.screen_h as i32 - self.win_h as i32).max(0)) as i16;
        self.win_x = x;
        self.win_y = y;
        self.conn.configure_window(
            self.win,
            &ConfigureWindowAux::new().x(x as i32).y(y as i32),
        )?;
        self.config.x = Some(x as i32);
        self.config.y = Some(y as i32);
        self.config.save();
        self.raise_widget()?;
        Ok(())
    }

    fn create_popup(&self, x: i16, y: i16, w: u16, h: u16) -> AppResult<Window> {
        let win = self.conn.generate_id()?;
        let mut aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .event_mask(
                EventMask::EXPOSURE
                    | EventMask::BUTTON_PRESS
                    | EventMask::BUTTON_RELEASE
                    | EventMask::POINTER_MOTION,
            );
        if self.argb {
            aux = aux.colormap(self.cmap);
        }
        self.conn.create_window(
            self.depth,
            win,
            self.root,
            x,
            y,
            w,
            h,
            0,
            WindowClass::INPUT_OUTPUT,
            self.visual,
            &aux,
        )?;
        Ok(win)
    }

    fn menu_origin(&self, ax: i32, ay: i32, mw: i32, mh: i32) -> (i16, i16) {
        let margin = (8.0 * self.scale).round() as i32;
        let dx = (16.0 * self.scale).round() as i32;
        let dy = (10.0 * self.scale).round() as i32;
        let max_x = (self.screen_w as i32 - mw - margin).max(margin);
        let max_y = (self.screen_h as i32 - mh - margin).max(margin);
        let x = (ax - dx).clamp(margin, max_x);
        let y = (ay - dy).clamp(margin, max_y);
        (x as i16, y as i16)
    }

    fn open_menu(&mut self, ax: i32, ay: i32) -> AppResult<()> {
        if self.menu.is_some() {
            self.close_menu()?;
        }
        let model = self.menu_model();
        let layout = MenuLayout::new(self.renderer.fonts(), self.scale, &model);
        let (mw, mh) = layout.closed_size();
        let (mx, my) = self.menu_origin(ax, ay, mw, mh);
        let win = self.create_popup(mx, my, mw as u16, mh as u16)?;
        let gc: Gcontext = self.conn.generate_id()?;
        self.conn.create_gc(
            gc,
            win,
            &CreateGCAux::new().foreground(0).background(0).graphics_exposures(0),
        )?;
        self.menu = Some(MenuState {
            win,
            gc,
            layout,
            model,
            sub_open: false,
            hover_main: None,
            hover_sub: None,
            anchor_x: ax,
            anchor_y: ay,
        });
        self.draw_menu()?;
        self.conn.map_window(win)?;
        self.conn.configure_window(
            win,
            &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
        )?;
        self.conn.flush()?;
        let reply = self
            .conn
            .grab_pointer(
                false,
                win,
                EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                NONE,
                NONE,
                CURRENT_TIME,
            )?
            .reply()?;
        if reply.status != xproto::GrabStatus::SUCCESS {
            self.close_menu()?;
        }
        Ok(())
    }

    fn close_menu(&mut self) -> AppResult<()> {
        if let Some(m) = self.menu.take() {
            let _ = self.conn.ungrab_pointer(CURRENT_TIME);
            let _ = self.conn.destroy_window(m.win);
            let _ = self.conn.free_gc(m.gc);
            let _ = self.conn.flush();
        }
        Ok(())
    }

    fn draw_menu(&mut self) -> AppResult<()> {
        let Some(m) = self.menu.as_ref() else {
            return Ok(());
        };
        let Some(pm) = menu::render_menu(
            self.renderer.fonts(),
            &m.layout,
            m.hover_main,
            m.hover_sub,
            m.sub_open,
        ) else {
            return Ok(());
        };
        let w = pm.width() as u16;
        let h = pm.height() as u16;
        let data = if self.argb {
            render::pixmap_to_x11(&pm)
        } else {
            render::pixmap_to_x11_bgrx(&pm)
        };
        self.conn.put_image(
            ImageFormat::Z_PIXMAP,
            m.win,
            m.gc,
            w,
            h,
            0,
            0,
            0,
            self.depth,
            &data,
        )?;
        self.conn.flush()?;
        Ok(())
    }

    fn refresh_menu(&mut self) -> AppResult<()> {
        let Some(m) = self.menu.as_ref() else {
            return Ok(());
        };
        let model = self.menu_model();
        let layout = MenuLayout::new(self.renderer.fonts(), self.scale, &model);
        let (win, sub_open, ax, ay, hover_main, hover_sub, old_model) = (
            m.win,
            m.sub_open,
            m.anchor_x,
            m.anchor_y,
            m.hover_main,
            m.hover_sub,
            m.model,
        );
        let (mw, mh) = if sub_open {
            layout.open_size()
        } else {
            layout.closed_size()
        };
        let (mx, my) = self.menu_origin(ax, ay, mw, mh);
        let hover_main = hover_main.filter(|&i| {
            i < layout.main_rows.len() && layout.main_rows[i].enabled && layout.main_rows[i].action.is_some()
        });
        let hover_sub = hover_sub.filter(|&i| {
            i < layout.sub_rows.len() && layout.sub_rows[i].enabled && layout.sub_rows[i].action.is_some()
        });
        if let Some(m) = self.menu.as_mut() {
            m.model = model;
            m.layout = layout;
            m.hover_main = hover_main;
            m.hover_sub = hover_sub;
            let _ = old_model;
        }
        self.conn.configure_window(
            win,
            &ConfigureWindowAux::new()
                .x(mx as i32)
                .y(my as i32)
                .width(mw as u32)
                .height(mh as u32),
        )?;
        self.draw_menu()?;
        Ok(())
    }

    fn apply_action(&mut self, action: Action) -> AppResult<()> {
        match action {
            Action::Topmost => {
                self.config.topmost = !self.config.topmost;
                self.config.save();
                if self.config.topmost {
                    self.raise_widget()?;
                }
            }
            Action::ClickThrough => {
                let enable = !self.click_through;
                self.set_click_through(enable)?;
            }
            Action::Autostart => {
                let enable = !autostart::is_enabled();
                if let Err(e) = autostart::set_enabled(enable) {
                    eprintln!("Rendimiento: {e}");
                }
            }
            Action::OpacityUp => {
                let pct = self.opacity_pct() + 5;
                self.set_opacity_pct(pct)?;
            }
            Action::OpacityDown => {
                let pct = self.opacity_pct() - 5;
                self.set_opacity_pct(pct)?;
            }
            Action::OpenSubmenu => {
                if let Some(m) = self.menu.as_mut() {
                    m.sub_open = !m.sub_open;
                    m.hover_main = None;
                    m.hover_sub = None;
                }
            }
            Action::FineUp => {
                let pct = self.opacity_pct() + 1;
                self.set_opacity_pct(pct)?;
            }
            Action::FineDown => {
                let pct = self.opacity_pct() - 1;
                self.set_opacity_pct(pct)?;
            }
            Action::Preset(p) => {
                self.set_opacity_pct(p)?;
            }
            Action::ResetPosition => {
                self.reset_position()?;
            }
            Action::Exit => {
                self.running = false;
                return Ok(());
            }
        }
        self.refresh_menu()?;
        Ok(())
    }

    fn begin_drag(&mut self, e: &xproto::ButtonPressEvent) -> AppResult<()> {
        self.dragging = Some((
            e.root_x as i32,
            e.root_y as i32,
            self.win_x as i32,
            self.win_y as i32,
        ));
        let _ = self
            .conn
            .grab_pointer(
                true,
                self.win,
                EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                NONE,
                NONE,
                CURRENT_TIME,
            )?
            .reply();
        Ok(())
    }

    fn end_drag(&mut self) -> AppResult<()> {
        if self.dragging.take().is_some() {
            let _ = self.conn.ungrab_pointer(CURRENT_TIME);
            self.conn.flush()?;
            self.save_position();
        }
        Ok(())
    }

    fn wheel_opacity(&mut self, state: KeyButMask, direction: i32) -> AppResult<()> {
        let step = if state.contains(KeyButMask::SHIFT) { 1 } else { 5 };
        let pct = self.opacity_pct() + direction * step;
        self.set_opacity_pct(pct)?;
        if self.menu.is_some() {
            self.refresh_menu()?;
        }
        Ok(())
    }

    fn handle_event(&mut self, event: Event) -> AppResult<()> {
        match event {
            Event::Expose(e) => {
                if e.window == self.win {
                    self.redraw_widget()?;
                } else if self.menu.as_ref().map(|m| m.win) == Some(e.window) {
                    self.draw_menu()?;
                } else if e.window == self.tray.win {
                    self.tray.redraw(&self.conn)?;
                }
            }
            Event::ButtonPress(e) => {
                let menu_win = self.menu.as_ref().map(|m| m.win);
                if menu_win == Some(e.event) {
                    let sub_open = self.menu.as_ref().map(|m| m.sub_open).unwrap_or(false);
                    let (hit, action) = {
                        let Some(m) = self.menu.as_ref() else {
                            return Ok(());
                        };
                        let hit = m.layout.hit(e.event_x as f32, e.event_y as f32, sub_open);
                        let action = m.layout.action_at(hit);
                        (hit, action)
                    };
                    if e.detail == 1 {
                        match hit {
                            Hit::Outside => self.close_menu()?,
                            _ => {
                                if let Some(action) = action {
                                    self.apply_action(action)?;
                                }
                            }
                        }
                    } else if e.detail == 3 {
                        self.close_menu()?;
                    }
                } else if e.event == self.win {
                    match e.detail {
                        1 => self.begin_drag(&e)?,
                        3 => self.open_menu(e.root_x as i32, e.root_y as i32)?,
                        4 => self.wheel_opacity(e.state, 1)?,
                        5 => self.wheel_opacity(e.state, -1)?,
                        _ => {}
                    }
                } else if e.event == self.tray.win {
                    match e.detail {
                        1 | 3 => self.open_menu(e.root_x as i32, e.root_y as i32)?,
                        _ => {}
                    }
                }
            }
            Event::ButtonRelease(e) => {
                if e.event == self.win && self.dragging.is_some() && e.detail == 1 {
                    self.end_drag()?;
                }
            }
            Event::MotionNotify(e) => {
                if let Some((sx, sy, wx, wy)) = self.dragging {
                    if e.event == self.win {
                        let nx = wx + (e.root_x as i32 - sx);
                        let ny = wy + (e.root_y as i32 - sy);
                        self.move_widget(nx, ny)?;
                    }
                } else if self.menu.as_ref().map(|m| m.win) == Some(e.event) {
                    let mut redraw = false;
                    if let Some(m) = self.menu.as_mut() {
                        let hit = m.layout.hit(e.event_x as f32, e.event_y as f32, m.sub_open);
                        let (hm, hs) = match hit {
                            Hit::Main(i) => {
                                let row = &m.layout.main_rows[i];
                                if row.enabled && row.action.is_some() {
                                    (Some(i), None)
                                } else {
                                    (None, None)
                                }
                            }
                            Hit::Sub(i) => {
                                let row = &m.layout.sub_rows[i];
                                if row.enabled && row.action.is_some() {
                                    (None, Some(i))
                                } else {
                                    (None, None)
                                }
                            }
                            Hit::Outside => (None, None),
                        };
                        if m.hover_main != hm || m.hover_sub != hs {
                            m.hover_main = hm;
                            m.hover_sub = hs;
                            redraw = true;
                        }
                    }
                    if redraw {
                        self.draw_menu()?;
                    }
                }
            }
            Event::ConfigureNotify(e) => {
                if e.window == self.tray.win {
                    let _ = self.tray.on_configure(&self.conn, e.width, e.height);
                }
            }
            Event::ReparentNotify(e) => {
                if e.window == self.tray.win {
                    self.tray.on_reparent(e.parent);
                }
            }
            Event::DestroyNotify(e) => {
                if e.window == self.tray.win && self.running {
                    // La bandeja destruyó el icono: se vuelve a crear.
                    if let Ok(new_tray) = Tray::new(
                        &self.conn,
                        self.tray_screen_num,
                        self.root,
                        self.tray_depth,
                        self.tray_visual,
                        self.scale,
                    ) {
                        self.tray = new_tray;
                        self.next_tray = Instant::now();
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn poll_single_instance(&mut self) -> AppResult<()> {
        let mut signals = 0u32;
        if let Some((listener, _)) = self.listener.as_ref() {
            loop {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let mut buf = [0u8; 32];
                        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                        let _ = stream.read(&mut buf);
                        signals += 1;
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }
        if signals > 0 {
            // Igual que en Windows: recuperar el widget (quitar «clic a través»
            // si estaba activo), traerlo al frente y abrir el menú.
            self.set_click_through(false)?;
            self.raise_widget()?;
            let ax = self.win_x as i32 + self.win_w as i32 / 2;
            let ay = self.win_y as i32 + self.win_h as i32 / 3;
            self.open_menu(ax, ay)?;
        }
        Ok(())
    }

    fn tick(&mut self) -> AppResult<()> {
        let now = Instant::now();
        if now >= self.next_metrics {
            self.sample = self.sampler.sample();
            self.next_metrics = now + Duration::from_secs(1);
            self.redraw_widget()?;
        }
        if now >= self.next_raise {
            self.next_raise = now + Duration::from_millis(1200);
            if self.config.topmost {
                self.conn.configure_window(
                    self.win,
                    &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
                )?;
            }
            if let Some(m) = &self.menu {
                self.conn.configure_window(
                    m.win,
                    &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
                )?;
            }
        }
        if now >= self.next_tray {
            self.next_tray = now + Duration::from_secs(2);
            self.tray.ensure_docked(&self.conn)?;
        }
        self.conn.flush()?;
        Ok(())
    }

    fn run(&mut self) -> AppResult<()> {
        self.conn.map_window(self.win)?;
        self.raise_widget()?;
        self.redraw_widget()?;
        self.conn.flush()?;

        while self.running {
            while let Some(ev) = self.conn.poll_for_event()? {
                self.handle_event(ev)?;
                if !self.running {
                    break;
                }
            }
            if !self.running {
                break;
            }
            self.poll_single_instance()?;
            self.tick()?;
            std::thread::sleep(Duration::from_millis(8));
        }
        let _ = self.close_menu();
        let _ = self.conn.ungrab_pointer(CURRENT_TIME);
        if let Some((_, path)) = self.listener.take() {
            let _ = fs::remove_file(path);
        }
        Ok(())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for arg in &args {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("Rendimiento {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            _ => {
                eprintln!("Rendimiento: opción no reconocida: {arg}");
                eprintln!("Prueba «Rendimiento --help».");
                std::process::exit(2);
            }
        }
    }

    let instance = acquire_instance();
    let listener = match instance {
        Instance::AlreadyRunning => return,
        Instance::Primary(listener) => listener,
    };

    let result = App::new(listener).and_then(|mut app| app.run());
    if let Err(e) = result {
        eprintln!("Rendimiento: {e}");
        std::process::exit(1);
    }
}
