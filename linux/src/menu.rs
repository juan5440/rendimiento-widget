// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Menú contextual propio de la versión Linux (ventana emergente X11 con
//! visual ARGB, sin GTK ni Qt). El submenú de ajuste fino se dibuja en el
//! mismo panel, a la derecha, cuando está abierto.

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::render::{baseline_for, draw_text, text_width, Fonts};

pub const OPACITY_PRESETS: [i32; 17] = [
    100, 95, 90, 85, 80, 75, 70, 65, 60, 55, 50, 45, 40, 35, 30, 25, 20,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Topmost,
    ClickThrough,
    Autostart,
    OpacityUp,
    OpacityDown,
    OpenSubmenu,
    FineUp,
    FineDown,
    Preset(i32),
    ResetPosition,
    Exit,
}

#[derive(Clone)]
pub struct Row {
    pub action: Option<Action>,
    pub label: String,
    pub checked: bool,
    pub enabled: bool,
    pub separator: bool,
}

impl Row {
    fn item(action: Action, label: impl Into<String>, checked: bool, enabled: bool) -> Self {
        Self {
            action: Some(action),
            label: label.into(),
            checked,
            enabled,
            separator: false,
        }
    }

    fn info(label: impl Into<String>) -> Self {
        Self {
            action: None,
            label: label.into(),
            checked: false,
            enabled: false,
            separator: false,
        }
    }

    fn sep() -> Self {
        Self {
            action: None,
            label: String::new(),
            checked: false,
            enabled: false,
            separator: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct MenuModel {
    pub topmost: bool,
    pub click_through: bool,
    pub autostart: bool,
    pub opacity_pct: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Main(usize),
    Sub(usize),
    Outside,
}

pub struct MenuLayout {
    pub scale: f32,
    pub main_w: f32,
    pub sub_w: f32,
    pub main_h: f32,
    pub sub_h: f32,
    pub sub_x: f32,
    pub gap: f32,
    pub main_rows: Vec<Row>,
    pub sub_rows: Vec<Row>,
    // Geometría vertical de filas (y, alto) relativa al panel.
    main_geom: Vec<(f32, f32)>,
    sub_geom: Vec<(f32, f32)>,
    pub row_h: f32,
    pub sep_h: f32,
    pub pad: f32,
    pub check_col: f32,
    pub font_px: f32,
    pub panel_r: f32,
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

fn build_rows(m: &MenuModel) -> (Vec<Row>, Vec<Row>) {
    let click_label = if m.click_through {
        "Quitar «clic a través» (recuperar widget)"
    } else {
        "Permitir clic a través"
    };
    let main = vec![
        Row::item(Action::Topmost, "Siempre encima", m.topmost, true),
        Row::item(Action::ClickThrough, click_label, m.click_through, true),
        Row::item(Action::Autostart, "Iniciar con la sesión", m.autostart, true),
        Row::sep(),
        Row::info(format!("Opacidad actual: {} %", m.opacity_pct)),
        Row::item(
            Action::OpacityUp,
            "Más opaco (+5 %) — rueda ↑",
            false,
            m.opacity_pct < 100,
        ),
        Row::item(
            Action::OpacityDown,
            "Más transparente (-5 %) — rueda ↓",
            false,
            m.opacity_pct > 20,
        ),
        Row::item(
            Action::OpenSubmenu,
            "Ajuste fino y valores (20 % a 100 %)  ›",
            false,
            true,
        ),
        Row::sep(),
        Row::item(Action::ResetPosition, "Restablecer posición", false, true),
        Row::item(Action::Exit, "Salir", false, true),
    ];
    let mut sub = vec![
        Row::item(
            Action::FineUp,
            "Más opaco (+1 %) — Mayús + rueda ↑",
            false,
            m.opacity_pct < 100,
        ),
        Row::item(
            Action::FineDown,
            "Más transparente (-1 %) — Mayús + rueda ↓",
            false,
            m.opacity_pct > 20,
        ),
        Row::sep(),
    ];
    for p in OPACITY_PRESETS {
        sub.push(Row::item(
            Action::Preset(p),
            format!("{p} %"),
            p == m.opacity_pct,
            true,
        ));
    }
    (main, sub)
}

impl MenuLayout {
    pub fn new(fonts: &Fonts, scale: f32, model: &MenuModel) -> Self {
        let (main_rows, sub_rows) = build_rows(model);
        let row_h = 30.0 * scale;
        let sep_h = 9.0 * scale;
        let pad = 6.0 * scale;
        let check_col = 24.0 * scale;
        let right_pad = 14.0 * scale;
        let font_px = 13.0 * scale;
        let font = fonts.font(false);

        let mut max_main = 0.0f32;
        for r in &main_rows {
            if !r.separator {
                max_main = max_main.max(text_width(font, font_px, &r.label, 0.0));
            }
        }
        let mut max_sub = 0.0f32;
        for r in &sub_rows {
            if !r.separator {
                max_sub = max_sub.max(text_width(font, font_px, &r.label, 0.0));
            }
        }
        let main_w = (pad * 2.0 + check_col + max_main + right_pad).ceil();
        let sub_w = (pad * 2.0 + check_col + max_sub + right_pad).ceil();

        let height_of = |rows: &[Row]| -> f32 {
            let mut h = pad * 2.0;
            for r in rows {
                h += if r.separator { sep_h } else { row_h };
            }
            h.ceil()
        };
        let main_h = height_of(&main_rows);
        let sub_h = height_of(&sub_rows);
        let geom_of = |rows: &[Row]| -> Vec<(f32, f32)> {
            let mut y = pad;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                let h = if r.separator { sep_h } else { row_h };
                out.push((y, h));
                y += h;
            }
            out
        };
        let main_geom = geom_of(&main_rows);
        let sub_geom = geom_of(&sub_rows);
        let gap = 4.0 * scale;
        Self {
            scale,
            main_w,
            sub_w,
            main_h,
            sub_h,
            sub_x: main_w + gap,
            gap,
            main_rows,
            sub_rows,
            main_geom,
            sub_geom,
            row_h,
            sep_h,
            pad,
            check_col,
            font_px,
            panel_r: 10.0 * scale,
        }
    }

    pub fn closed_size(&self) -> (i32, i32) {
        (self.main_w.ceil() as i32, self.main_h.ceil() as i32)
    }

    pub fn open_size(&self) -> (i32, i32) {
        (
            (self.sub_x + self.sub_w).ceil() as i32,
            self.main_h.max(self.sub_h).ceil() as i32,
        )
    }

    fn panel_hit(geom: &[(f32, f32)], rows: &[Row], pad: f32, y: f32) -> Option<usize> {
        if y < 0.0 {
            return None;
        }
        for (i, &(ry, rh)) in geom.iter().enumerate() {
            let _ = pad;
            if y >= ry && y < ry + rh {
                return if rows[i].separator { None } else { Some(i) };
            }
        }
        None
    }

    pub fn hit(&self, x: f32, y: f32, sub_open: bool) -> Hit {
        if x >= 0.0 && x < self.main_w {
            if let Some(i) = Self::panel_hit(&self.main_geom, &self.main_rows, self.pad, y) {
                return Hit::Main(i);
            }
        }
        if sub_open && x >= self.sub_x && x < self.sub_x + self.sub_w {
            if let Some(i) = Self::panel_hit(&self.sub_geom, &self.sub_rows, self.pad, y) {
                return Hit::Sub(i);
            }
        }
        Hit::Outside
    }

    pub fn action_at(&self, hit: Hit) -> Option<Action> {
        match hit {
            Hit::Main(i) => self.main_rows.get(i).and_then(|r| {
                if r.enabled {
                    r.action
                } else {
                    None
                }
            }),
            Hit::Sub(i) => self.sub_rows.get(i).and_then(|r| {
                if r.enabled {
                    r.action
                } else {
                    None
                }
            }),
            Hit::Outside => None,
        }
    }
}

fn fill_round(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    let mut pb = PathBuilder::new();
    if r <= 0.01 {
        pb.push_rect(tiny_skia::Rect::from_xywh(x, y, w, h).unwrap());
    } else {
        const K: f32 = 0.552_284_8;
        let k = K * r;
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
    }
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_round_outline(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color, width: f32) {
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
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Default::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_check(pm: &mut Pixmap, x: f32, cy: f32, scale: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.move_to(x, cy);
    pb.line_to(x + 4.0 * scale, cy + 4.0 * scale);
    pb.line_to(x + 11.0 * scale, cy - 5.0 * scale);
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: 2.0 * scale,
            line_cap: tiny_skia::LineCap::Round,
            line_join: tiny_skia::LineJoin::Round,
            ..Default::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_panel(
    pm: &mut Pixmap,
    fonts: &Fonts,
    panel_x: f32,
    panel_w: f32,
    panel_h: f32,
    rows: &[Row],
    geom: &[(f32, f32)],
    hover: Option<usize>,
    l: &MenuLayout,
) {
    let s = l.scale;
    // Sombra interior simulada con un borde oscuro y el panel.
    fill_round(pm, panel_x, 0.0, panel_w, panel_h, l.panel_r, rgba(16, 21, 34, 252));
    stroke_round_outline(
        pm,
        panel_x + 0.5 * s,
        0.5 * s,
        panel_w - s,
        panel_h - s,
        l.panel_r,
        rgba(255, 255, 255, 30),
        s,
    );

    let font = fonts.font(false);
    for (i, row) in rows.iter().enumerate() {
        let (ry, rh) = geom[i];
        let cy = ry + rh * 0.5;
        if row.separator {
            fill_round(
                pm,
                panel_x + l.pad + 8.0 * s,
                cy - 0.5 * s,
                panel_w - l.pad * 2.0 - 16.0 * s,
                1.0 * s,
                0.5 * s,
                rgba(255, 255, 255, 24),
            );
            continue;
        }
        if hover == Some(i) && row.enabled {
            let interactive = row.action.is_some();
            if interactive {
                fill_round(
                    pm,
                    panel_x + l.pad * 0.6,
                    ry + 1.5 * s,
                    panel_w - l.pad * 1.2,
                    rh - 3.0 * s,
                    7.0 * s,
                    rgba(37, 99, 235, 150),
                );
            }
        }
        let text_x = panel_x + l.pad + l.check_col;
        let baseline = baseline_for(font, l.font_px, cy);
        let color = if !row.enabled {
            rgba(135, 149, 174, 210)
        } else if row.action.is_some() {
            rgba(238, 243, 253, 255)
        } else {
            rgba(170, 184, 208, 235)
        };
        draw_text(
            pm,
            font,
            l.font_px,
            &row.label,
            color,
            text_x,
            baseline,
            0,
            0.0,
        );
        if row.checked {
            draw_check(
                pm,
                panel_x + l.pad + 4.0 * s,
                cy,
                s,
                rgba(103, 232, 249, 255),
            );
        }
    }
}

/// Dibuja el menú completo en un mapa de bits del tamaño indicado.
pub fn render_menu(
    fonts: &Fonts,
    layout: &MenuLayout,
    hover_main: Option<usize>,
    hover_sub: Option<usize>,
    sub_open: bool,
) -> Option<Pixmap> {
    let (w, h) = if sub_open {
        layout.open_size()
    } else {
        layout.closed_size()
    };
    let mut pm = Pixmap::new(w.max(1) as u32, h.max(1) as u32)?;
    draw_panel(
        &mut pm,
        fonts,
        0.0,
        layout.main_w,
        layout.main_h,
        &layout.main_rows,
        &layout.main_geom,
        hover_main,
        layout,
    );
    if sub_open {
        draw_panel(
            &mut pm,
            fonts,
            layout.sub_x,
            layout.sub_w,
            layout.sub_h,
            &layout.sub_rows,
            &layout.sub_geom,
            hover_sub,
            layout,
        );
    }
    Some(pm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_go_down_to_20() {
        assert_eq!(OPACITY_PRESETS[0], 100);
        assert_eq!(*OPACITY_PRESETS.last().unwrap(), 20);
        assert!(OPACITY_PRESETS.windows(2).all(|w| w[0] > w[1]));
    }

    #[test]
    fn menu_rows_include_submenu_and_no_hotkeys() {
        let model = MenuModel {
            topmost: true,
            click_through: false,
            autostart: false,
            opacity_pct: 80,
        };
        let (main, sub) = build_rows(&model);
        assert!(main.iter().any(|r| r.action == Some(Action::OpenSubmenu)));
        assert!(sub.iter().any(|r| r.action == Some(Action::Preset(20))));
        for r in main.iter().chain(sub.iter()) {
            let lower = r.label.to_lowercase();
            assert!(!lower.contains("ctrl"));
            assert!(!lower.contains("alt"));
        }
    }
}
