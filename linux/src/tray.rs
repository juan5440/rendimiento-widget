// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Icono de bandeja del sistema para Linux mediante el protocolo XEmbed
//! (`_NET_SYSTEM_TRAY_S<n>`), sin depender de GTK, Qt ni D-Bus.
//!
//! Si el escritorio no ofrece una bandeja XEmbed compatible, el icono
//! simplemente no se muestra y el widget sigue siendo controlable con el
//! botón derecho (mientras «clic a través» esté desactivado) o volviendo a
//! abrir la aplicación, que recupera el widget y muestra el menú.

use std::error::Error;
use std::time::{Duration, Instant};

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};
use x11rb::connection::Connection;
use x11rb::wrapper::ConnectionExt as WrapperExt;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::{CURRENT_TIME, NONE};

use crate::render::pixmap_to_x11_bgrx;

const XEMBED_MAPPED: u32 = 1;
const SYSTEM_TRAY_REQUEST_DOCK: u32 = 0;

pub struct Tray {
    pub win: Window,
    pub gc: Gcontext,
    pub size: u16,
    pub embedded: bool,
    root: Window,
    depth: u8,
    selection_atom: Atom,
    opcode_atom: Atom,
    xembed_info_atom: Atom,
    docked_owner: Window,
    last_dock: Instant,
    last_unmap: Instant,
}

fn intern(conn: &RustConnection, name: &str) -> Result<Atom, Box<dyn Error>> {
    Ok(conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
}

impl Tray {
    pub fn new(
        conn: &RustConnection,
        screen_num: usize,
        root: Window,
        depth: u8,
        visual: u32,
        scale: f32,
    ) -> Result<Self, Box<dyn Error>> {
        let size = ((24.0 * scale).round() as u16).clamp(16, 64);
        let win = conn.generate_id()?;
        let gc: Gcontext = conn.generate_id()?;
        let aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .event_mask(
                EventMask::EXPOSURE
                    | EventMask::BUTTON_PRESS
                    | EventMask::BUTTON_RELEASE
                    | EventMask::STRUCTURE_NOTIFY
                    | EventMask::PROPERTY_CHANGE,
            );
        // Se crea fuera de la pantalla para que nunca parpadee en la esquina
        // superior izquierda antes de que la bandeja lo adopte.
        conn.create_window(
            depth,
            win,
            root,
            -10000,
            -10000,
            size,
            size,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &aux,
        )?;
        conn.create_gc(
            gc,
            win,
            &CreateGCAux::new().foreground(0).background(0),
        )?;

        let selection_atom = intern(conn, &format!("_NET_SYSTEM_TRAY_S{screen_num}"))?;
        let opcode_atom = intern(conn, "_NET_SYSTEM_TRAY_OPCODE")?;
        let xembed_info_atom = intern(conn, "_XEMBED_INFO")?;
        let _ = intern(conn, "_XEMBED")?;

        conn.change_property32(
            PropMode::REPLACE,
            win,
            xembed_info_atom,
            xembed_info_atom,
            &[0, XEMBED_MAPPED],
        )?;

        let now = Instant::now();
        let tray = Self {
            win,
            gc,
            size,
            embedded: false,
            root,
            depth,
            selection_atom,
            opcode_atom,
            xembed_info_atom,
            docked_owner: NONE,
            last_dock: now - Duration::from_secs(10),
            last_unmap: now - Duration::from_secs(10),
        };
        tray.redraw(conn)?;
        conn.flush()?;
        Ok(tray)
    }

    pub fn redraw(&self, conn: &RustConnection) -> Result<(), Box<dyn Error>> {
        let pm = render_icon(self.size as f32)?;
        let data = if self.depth >= 32 {
            crate::render::pixmap_to_x11(&pm)
        } else {
            pixmap_to_x11_bgrx(&pm)
        };
        conn.put_image(
            ImageFormat::Z_PIXMAP,
            self.win,
            self.gc,
            self.size,
            self.size,
            0,
            0,
            0,
            self.depth,
            &data,
        )?;
        Ok(())
    }

    pub fn on_reparent(&mut self, parent: Window) {
        self.embedded = parent != NONE && parent != self.root;
    }

    pub fn on_configure(&mut self, conn: &RustConnection, w: u16, h: u16) -> Result<(), Box<dyn Error>> {
        let side = w.min(h);
        if side >= 8 && side <= 64 && side != self.size {
            self.size = side;
            self.redraw(conn)?;
            conn.flush()?;
        }
        Ok(())
    }

    /// Comprueba periódicamente qué aplicación posee la bandeja del sistema y
    /// solicita el acoplamiento (dock) del icono cuando corresponde.
    pub fn ensure_docked(&mut self, conn: &RustConnection) -> Result<(), Box<dyn Error>> {
        let owner = conn.get_selection_owner(self.selection_atom)?.reply()?.owner;
        let now = Instant::now();
        if owner == NONE {
            self.docked_owner = NONE;
            self.embedded = false;
            if now.duration_since(self.last_unmap) > Duration::from_secs(2) {
                let _ = conn.unmap_window(self.win);
                self.last_unmap = now;
            }
            return Ok(());
        }
        let need_dock = owner != self.docked_owner
            || (!self.embedded && now.duration_since(self.last_dock) > Duration::from_secs(2));
        if need_dock {
            if !self.embedded {
                conn.configure_window(
                    self.win,
                    &ConfigureWindowAux::new().x(-10000).y(-10000),
                )?;
            }
            conn.change_property32(
                PropMode::REPLACE,
                self.win,
                self.xembed_info_atom,
                self.xembed_info_atom,
                &[0, XEMBED_MAPPED],
            )?;
            conn.map_window(self.win)?;
            let ev = ClientMessageEvent::new(
                32,
                owner,
                self.opcode_atom,
                [CURRENT_TIME, SYSTEM_TRAY_REQUEST_DOCK, self.win, 0, 0],
            );
            conn.send_event(false, owner, EventMask::NO_EVENT, ev)?;
            self.docked_owner = owner;
            self.last_dock = now;
            conn.flush()?;
        }
        Ok(())
    }
}

fn rounded_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color, stroke: Option<f32>) {
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    const K: f32 = 0.552_284_8;
    let k = K * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    match stroke {
        Some(width) => {
            let s = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            pm.stroke_path(&path, &paint, &s, Transform::identity(), None);
        }
        None => {
            pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// Icono cuadrado de 24 ppp lógicos: fondo azul oscuro, anillo cian y punto
/// central claro, a juego con el icono de la aplicación.
fn render_icon(size: f32) -> Result<Pixmap, Box<dyn Error>> {
    let s = size.round().max(8.0) as u32;
    let mut pm = Pixmap::new(s, s).ok_or("No se pudo reservar memoria para el icono")?;
    let sz = s as f32;

    // Fondo completo (el tray XEmbed suele usar visual de 24 bits).
    rounded_rect(&mut pm, 0.0, 0.0, sz, sz, 0.0, Color::from_rgba8(15, 23, 42, 255), None);
    // Tarjeta interior redondeada con degradado muy sutil simulado en dos capas.
    rounded_rect(
        &mut pm,
        sz * 0.08,
        sz * 0.08,
        sz * 0.84,
        sz * 0.84,
        sz * 0.20,
        Color::from_rgba8(30, 41, 66, 255),
        None,
    );
    let cx = sz * 0.5;
    let cy = sz * 0.5;
    let ring_r = sz * 0.27;
    if let Some(circle) = PathBuilder::from_circle(cx, cy, ring_r) {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(56, 189, 248, 255));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: sz * 0.11,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pm.stroke_path(&circle, &paint, &stroke, Transform::identity(), None);
    }
    if let Some(circle) = PathBuilder::from_circle(cx, cy, sz * 0.085) {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(241, 245, 249, 255));
        paint.anti_alias = true;
        pm.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
    }
    Ok(pm)
}
