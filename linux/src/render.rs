// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Dibujo del widget y utilidades de texto para Linux.
//!
//! Todo se pinta por software con `tiny-skia` en un mapa de bits RGBA
//! premultiplicado que después se envía a una ventana X11 con visual ARGB de
//! 32 bits. Los textos se rasterizan con `ab_glyph` usando una fuente del
//! sistema (DejaVu Sans, Liberation Sans o la que devuelva `fc-match`).
//!
//! La capa estática (sombra, tarjeta, títulos, pistas…) se guarda en caché
//! mientras no cambian la opacidad ni la presencia de la fila de GPU; cada
//! fotograma parte de una copia y solo dibuja encima los valores dinámicos.

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, Rect, SpreadMode, Stroke, Transform,
};

use crate::metrics::Battery;

// --- Geometría lógica (a 96 ppp). La ventana incluye 16 px de margen para la sombra.
pub const WIN_W: f32 = 332.0;
pub const WIN_H: f32 = 228.0;
const MARGIN: f32 = 16.0;
const CARD_W: f32 = 300.0;
const CARD_H: f32 = 196.0;
const CARD_R: f32 = 22.0;

const COL_X: f32 = 122.0;
const COL_W: f32 = 160.0;
const BAR_H: f32 = 6.0;
const BAR_DY: f32 = 13.5;
const ROW_RAM_GPU: f32 = 62.0;
const ROW_RAM_ONLY: f32 = 77.5;
const ROW_GPU: f32 = 111.0;

const NET_Y: f32 = 167.5;
const NET_GAP: f32 = 5.0;
const NET_RIGHT: f32 = 282.0;

#[derive(Clone, Copy)]
pub struct Frame {
    pub cpu: f32,
    pub ram_pct: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<f32>,
    pub net_up: f64,
    pub net_down: f64,
    pub battery: Option<Battery>,
    pub opacity: f32,
}

pub fn window_pixels(scale: f32) -> (i32, i32) {
    (
        (WIN_W * scale).round() as i32,
        (WIN_H * scale).round() as i32,
    )
}

#[inline]
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

#[inline]
fn with_alpha(c: (u8, u8, u8), a: u8) -> Color {
    rgba(c.0, c.1, c.2, a)
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

// ---------------------------------------------------------------------------
// Tipografías
// ---------------------------------------------------------------------------

pub struct Fonts {
    regular: Arc<FontVec>,
    bold: Arc<FontVec>,
}

fn candidate_paths() -> Vec<PathBuf> {
    vec![
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
        "/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect()
}

fn candidate_bold_paths() -> Vec<PathBuf> {
    vec![
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
        "/usr/share/fonts/liberation-sans/LiberationSans-Bold.ttf",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect()
}

fn fc_match(pattern: &str) -> Option<PathBuf> {
    let out = Command::new("fc-match")
        .args(["-f", "%{file}", pattern])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8(out.stdout).ok()?;
    let path = path.trim();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

fn load_first_data(paths: &[PathBuf], pattern: &str) -> Option<Vec<u8>> {
    for p in paths {
        if let Ok(data) = std::fs::read(p) {
            if FontVec::try_from_vec_and_index(data.clone(), 0).is_ok() {
                return Some(data);
            }
        }
    }
    if let Some(p) = fc_match(pattern) {
        if let Ok(data) = std::fs::read(p) {
            if FontVec::try_from_vec_and_index(data.clone(), 0).is_ok() {
                return Some(data);
            }
        }
    }
    None
}

impl Fonts {
    pub fn load() -> Option<Self> {
        let regular_data = load_first_data(&candidate_paths(), "sans-serif")?;
        let regular = FontVec::try_from_vec_and_index(regular_data.clone(), 0).ok()?;
        let bold = load_first_data(&candidate_bold_paths(), "sans-serif:bold")
            .or_else(|| load_first_data(&candidate_bold_paths(), "sans-serif"))
            .and_then(|data| FontVec::try_from_vec_and_index(data, 0).ok())
            .or_else(|| FontVec::try_from_vec_and_index(regular_data, 0).ok())?;
        Some(Self {
            regular: Arc::new(regular),
            bold: Arc::new(bold),
        })
    }

    pub fn font(&self, bold: bool) -> &FontVec {
        if bold {
            &self.bold
        } else {
            &self.regular
        }
    }
}

/// Ancho en píxeles físicos de un texto con un tamaño de fuente en píxeles.
pub fn text_width(font: &FontVec, px: f32, text: &str, tracking: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    let mut w = 0.0;
    let mut count = 0usize;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        w += scaled.h_advance(id);
        count += 1;
    }
    if count > 1 {
        w += tracking * (count - 1) as f32;
    }
    w
}

/// Dibuja texto con alineación izquierda, centrada o derecha.
/// `x` y `baseline` están en píxeles físicos.
pub fn draw_text(
    pixmap: &mut Pixmap,
    font: &FontVec,
    px: f32,
    text: &str,
    color: Color,
    x: f32,
    baseline: f32,
    align: u8,
    tracking: f32,
) -> f32 {
    // align: 0 = izquierda, 1 = centro, 2 = derecha
    let total = text_width(font, px, text, tracking);
    let mut pen_x = match align {
        1 => x - total * 0.5,
        2 => x - total,
        _ => x,
    };
    let scale = PxScale::from(px);
    let scaled = font.as_scaled(scale);
    let base = color.to_color_u8();
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        if ch != ' ' {
            let glyph = id.with_scale_and_position(scale, ab_glyph::point(pen_x, baseline));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                let ox = bounds.min.x as i32;
                let oy = bounds.min.y as i32;
                let w = pixmap.width() as i32;
                let h = pixmap.height() as i32;
                outlined.draw(|gx, gy, coverage| {
                    let px_i = ox + gx as i32;
                    let py_i = oy + gy as i32;
                    if px_i < 0 || py_i < 0 || px_i >= w || py_i >= h || coverage <= 0.0 {
                        return;
                    }
                    blend_pixel(pixmap, px_i as usize, py_i as usize, base, coverage);
                });
            }
        }
        pen_x += scaled.h_advance(id) + tracking;
    }
    total
}

#[inline]
fn blend_pixel(pixmap: &mut Pixmap, x: usize, y: usize, color: tiny_skia::ColorU8, coverage: f32) {
    let idx = (y * pixmap.width() as usize + x) * 4;
    let data = pixmap.data_mut();
    let c = coverage.clamp(0.0, 1.0);
    let sa = (color.alpha() as f32 / 255.0) * c;
    if sa <= 0.0 {
        return;
    }
    let sr = (color.red() as f32 / 255.0) * sa;
    let sg = (color.green() as f32 / 255.0) * sa;
    let sb = (color.blue() as f32 / 255.0) * sa;
    let inv = 1.0 - sa;
    let dr = data[idx] as f32 / 255.0;
    let dg = data[idx + 1] as f32 / 255.0;
    let db = data[idx + 2] as f32 / 255.0;
    let da = data[idx + 3] as f32 / 255.0;
    let out_a = sa + da * inv;
    let out_r = sr + dr * inv;
    let out_g = sg + dg * inv;
    let out_b = sb + db * inv;
    data[idx] = (out_r.clamp(0.0, 1.0) * 255.0).round() as u8;
    data[idx + 1] = (out_g.clamp(0.0, 1.0) * 255.0).round() as u8;
    data[idx + 2] = (out_b.clamp(0.0, 1.0) * 255.0).round() as u8;
    data[idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
}

/// Línea base para centrar verticalmente un texto en `center_y` (píxeles).
pub fn baseline_for(font: &FontVec, px: f32, center_y: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    center_y + (scaled.ascent() + scaled.descent()) * 0.5
}

// ---------------------------------------------------------------------------
// Rutas
// ---------------------------------------------------------------------------

fn round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.01 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    // Arcos de cuarto de círculo con curvas Bézier cúbicas (kappa).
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
    pb.finish()
}

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<tiny_skia::Path> {
    PathBuilder::from_circle(cx, cy, r.max(0.0))
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<tiny_skia::Path> {
    if rx <= 0.0 || ry <= 0.0 {
        return None;
    }
    let r = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)?;
    let mut pb = PathBuilder::new();
    pb.push_oval(r);
    pb.finish()
}

fn arc_path(cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> Option<tiny_skia::Path> {
    if sweep_deg.abs() < 0.01 {
        return None;
    }
    let steps = ((sweep_deg.abs() / 3.0).ceil() as usize).max(2);
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let ang = (start_deg + sweep_deg * t).to_radians();
        let px = cx + r * ang.cos();
        let py = cy + r * ang.sin();
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.finish()
}

// ---------------------------------------------------------------------------
// Renderer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
struct CacheKey {
    opacity_milli: u32,
    gpu: bool,
}

pub struct Renderer {
    pub scale: f32,
    pub width: u32,
    pub height: u32,
    fonts: Fonts,
    base: Option<Pixmap>,
    frame: Option<Pixmap>,
    cache_key: Option<CacheKey>,
}

impl Renderer {
    pub fn new(scale: f32) -> Option<Self> {
        let fonts = Fonts::load()?;
        let (w, h) = window_pixels(scale);
        let base = Pixmap::new(w as u32, h as u32)?;
        let frame = Pixmap::new(w as u32, h as u32)?;
        Some(Self {
            scale,
            width: w as u32,
            height: h as u32,
            fonts,
            base: Some(base),
            frame: Some(frame),
            cache_key: None,
        })
    }

    pub fn fonts(&self) -> &Fonts {
        &self.fonts
    }

    #[inline]
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }

    fn fill_path(&self, pm: &mut Pixmap, path: &tiny_skia::Path, color: Color) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    fn stroke_path(&self, pm: &mut Pixmap, path: &tiny_skia::Path, color: Color, width: f32) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pm.stroke_path(path, &paint, &stroke, Transform::identity(), None);
    }

    fn fill_rr(
        &self,
        pm: &mut Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: Color,
    ) {
        let s = self.scale;
        if let Some(p) = round_rect_path(x * s, y * s, w * s, h * s, r * s) {
            self.fill_path(pm, &p, color);
        }
    }

    fn stroke_rr(
        &self,
        pm: &mut Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: Color,
        width: f32,
    ) {
        let s = self.scale;
        if let Some(p) = round_rect_path(x * s, y * s, w * s, h * s, r * s) {
            self.stroke_path(pm, &p, color, width * s);
        }
    }

    fn fill_ellipse(
        &self,
        pm: &mut Pixmap,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        color: Color,
    ) {
        let s = self.scale;
        if let Some(p) = ellipse_path(cx * s, cy * s, rx * s, ry * s) {
            self.fill_path(pm, &p, color);
        }
    }

    fn text(
        &self,
        pm: &mut Pixmap,
        text: &str,
        px: f32,
        bold: bool,
        color: Color,
        center_y: f32,
        x: f32,
        align: u8,
        tracking: f32,
    ) -> f32 {
        let s = self.scale;
        let font = self.fonts.font(bold);
        let font_px = px * s;
        let cy = center_y * s;
        let fy = baseline_for(font, font_px, cy);
        draw_text(pm, font, font_px, text, color, x * s, fy, align, tracking * s) / s
    }

    fn measure(&self, text: &str, px: f32, bold: bool, tracking: f32) -> f32 {
        let s = self.scale;
        let font = self.fonts.font(bold);
        text_width(font, px * s, text, tracking * s) / s
    }

    fn bar_track(&self, pm: &mut Pixmap, label_y: f32) {
        self.fill_rr(
            pm,
            COL_X,
            label_y + BAR_DY,
            COL_W,
            BAR_H,
            BAR_H * 0.5,
            rgba(255, 255, 255, 22),
        );
    }

    fn bar_fill(
        &self,
        pm: &mut Pixmap,
        pct: f32,
        label_y: f32,
        light: (u8, u8, u8),
        dark: (u8, u8, u8),
    ) {
        let pct = pct.clamp(0.0, 100.0);
        let fw = (COL_W * pct / 100.0).clamp(0.0, COL_W);
        if fw <= 0.03 {
            return;
        }
        let w = fw.max(BAR_H);
        let s = self.scale;
        let y = (label_y + BAR_DY) * s;
        let x = COL_X * s;
        let Some(path) = round_rect_path(x, y, w * s, BAR_H * s, BAR_H * 0.5 * s) else {
            return;
        };
        let grad = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x + COL_W * s, y),
            vec![
                GradientStop::new(0.0, with_alpha(light, 255)),
                GradientStop::new(1.0, with_alpha(dark, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        let mut paint = Paint::default();
        if let Some(g) = grad {
            paint.shader = g.into();
            paint.anti_alias = true;
            pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn battery_icon(&self, pm: &mut Pixmap, x: f32, cy: f32, pct: f32, charging: bool) {
        let (iw, ih) = (21.0f32, 11.0f32);
        let iy = cy - ih * 0.5;
        let outline = rgba(198, 208, 226, 215);

        self.stroke_rr(pm, x, iy, iw, ih, 3.2, outline, 1.25);
        self.fill_rr(pm, x + iw + 1.2, cy - 2.4, 2.2, 4.8, 1.1, outline);

        let inner_w = iw - 5.0;
        let fw = (inner_w * (pct / 100.0).clamp(0.0, 1.0)).clamp(0.0, inner_w);
        if fw > 0.2 {
            let w = fw.max(1.8);
            let color = if charging {
                rgba(52, 211, 153, 255)
            } else if pct <= 20.0 {
                rgba(248, 113, 113, 255)
            } else {
                rgba(226, 232, 240, 255)
            };
            self.fill_rr(pm, x + 2.5, iy + 2.5, w, ih - 5.0, 1.2, color);
        }
    }

    // --- Capa estática -------------------------------------------------------

    fn draw_static(&self, f: &Frame, pm: &mut Pixmap) {
        let s = self.scale;
        let has_gpu = f.gpu.is_some();

        // (1) Sombra suave: capas concéntricas de alfa decreciente.
        let layers = 14;
        for i in 0..layers {
            let k = i as f32;
            let spread = 14.0 - k;
            let a = (1.4 + k * 0.42).round() as u8;
            self.fill_rr(
                pm,
                MARGIN - spread,
                MARGIN - spread + 3.0,
                CARD_W + spread * 2.0,
                CARD_H + spread * 2.0,
                CARD_R + spread,
                rgba(0, 0, 0, a),
            );
        }

        // (2) Tarjeta de cristal oscuro con degradado diagonal.
        let op = f.opacity.clamp(0.0, 1.0);
        let a_top = (236.0 * op).round().clamp(0.0, 255.0) as u8;
        let a_bot = (232.0 * op).round().clamp(0.0, 255.0) as u8;
        if let Some(card) = round_rect_path(
            MARGIN * s,
            MARGIN * s,
            CARD_W * s,
            CARD_H * s,
            CARD_R * s,
        ) {
            let grad = LinearGradient::new(
                Point::from_xy(MARGIN * s, MARGIN * s),
                Point::from_xy((MARGIN + CARD_W) * s, (MARGIN + CARD_H) * s),
                vec![
                    GradientStop::new(0.0, rgba(40, 51, 76, a_top)),
                    GradientStop::new(1.0, rgba(13, 17, 27, a_bot)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            );
            if let Some(g) = grad {
                let mut paint = Paint::default();
                paint.shader = g.into();
                paint.anti_alias = true;
                pm.fill_path(&card, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

        // Halos de color muy tenues, contenidos dentro de la tarjeta.
        let glow_blue = [0.055f32, 0.045, 0.032, 0.020];
        for (i, a) in glow_blue.iter().enumerate() {
            let r = 58.0 - i as f32 * 12.0;
            self.fill_ellipse(pm, 62.0, 94.0, r, r * 0.86, rgba(56, 189, 248, (a * 255.0) as u8));
        }
        let glow_purple = [0.040f32, 0.032, 0.022];
        for (i, a) in glow_purple.iter().enumerate() {
            let r = 42.0 - i as f32 * 10.0;
            self.fill_ellipse(
                pm,
                246.0,
                152.0,
                r,
                r * 0.82,
                rgba(139, 92, 246, (a * 255.0) as u8),
            );
        }

        // Borde con brillo superior.
        if let Some(border) =
            round_rect_path((MARGIN + 0.5) * s, (MARGIN + 0.5) * s, (CARD_W - 1.0) * s, (CARD_H - 1.0) * s, (CARD_R - 0.5) * s)
        {
            let grad = LinearGradient::new(
                Point::from_xy(MARGIN * s, MARGIN * s),
                Point::from_xy((MARGIN + CARD_W) * s, (MARGIN + CARD_H) * s),
                vec![
                    GradientStop::new(0.0, rgba(255, 255, 255, 100)),
                    GradientStop::new(1.0, rgba(255, 255, 255, 16)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            );
            if let Some(g) = grad {
                let mut paint = Paint::default();
                paint.shader = g.into();
                paint.anti_alias = true;
                let stroke = Stroke {
                    width: s,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                };
                pm.stroke_path(&border, &paint, &stroke, Transform::identity(), None);
            }
        }

        // (3) Cabecera: punto luminoso y título.
        self.fill_ellipse(pm, 21.0, 24.5, 6.5, 6.5, rgba(56, 189, 248, 42));
        self.fill_ellipse(pm, 21.0, 24.5, 2.7, 2.7, rgba(125, 226, 252, 255));
        self.text(
            pm,
            "RENDIMIENTO",
            10.0,
            true,
            rgba(150, 164, 190, 230),
            24.5,
            31.0,
            0,
            0.9,
        );

        // (4) Anillo de CPU: pista y rótulo.
        let (cx, cy, r, pw) = (60.0f32, 92.0f32, 38.0f32, 7.5f32);
        if let Some(track) = circle_path(cx * s, cy * s, r * s) {
            self.stroke_path(pm, &track, rgba(255, 255, 255, 24), pw * s);
        }
        self.text(pm, "CPU", 8.6, true, rgba(138, 152, 178, 255), 108.5, cx, 1, 1.4);

        // (5) Columna derecha: etiquetas y pistas.
        let ram_y = if has_gpu { ROW_RAM_GPU } else { ROW_RAM_ONLY };
        self.text(pm, "Memoria", 11.5, false, rgba(170, 181, 202, 232), ram_y, COL_X, 0, 0.0);
        self.bar_track(pm, ram_y);
        if has_gpu {
            self.text(pm, "GPU", 11.5, false, rgba(170, 181, 202, 232), ROW_GPU, COL_X, 0, 0.0);
            self.bar_track(pm, ROW_GPU);
        }

        // (6) Separador.
        self.fill_rr(pm, 18.0, 148.0, 264.0, 1.2, 0.6, rgba(255, 255, 255, 20));

        // (7) Flecha de subida.
        self.text(pm, "↑", 11.5, true, rgba(56, 189, 248, 255), NET_Y, 18.0, 0, 0.0);
    }

    // --- Capa dinámica -------------------------------------------------------

    fn draw_dynamic(&self, f: &Frame, pm: &mut Pixmap) {
        let s = self.scale;

        // (4) Arco de CPU y porcentaje central.
        let (cx, cy, r, pw) = (60.0f32, 92.0f32, 38.0f32, 7.5f32);
        let cpu = f.cpu.clamp(0.0, 100.0);
        let (cr, cg, cb) = cpu_color(cpu);
        let sweep = cpu * 3.6;
        if sweep > 0.35 {
            if let Some(arc) = arc_path(cx * s, cy * s, r * s, -90.0, sweep) {
                self.stroke_path(pm, &arc, rgba(cr, cg, cb, 46), 13.0 * s);
                self.stroke_path(pm, &arc, rgba(cr, cg, cb, 255), pw * s);
            }
        }
        let cpu_text = format!("{}%", cpu.round() as i32);
        self.text(pm, &cpu_text, 23.0, true, rgba(246, 249, 255, 252), 86.5, cx, 1, 0.0);

        // (3b) Batería (icono + texto), alineada al borde derecho.
        if let Some(b) = f.battery {
            let pct = b.percent.clamp(0.0, 100.0);
            let label = if b.charging {
                format!("Cargando · {}%", pct.round() as i32)
            } else {
                format!("{}%", pct.round() as i32)
            };
            let tw = self.text(
                pm,
                &label,
                10.5,
                true,
                rgba(214, 222, 238, 235),
                24.5,
                NET_RIGHT,
                2,
                0.0,
            );
            let icon_x = NET_RIGHT - tw - 5.0 - 24.5;
            self.battery_icon(pm, icon_x, 24.5, pct, b.charging);
        }

        // (5) Columna derecha: valores, rellenos y subtexto de memoria.
        let has_gpu = f.gpu.is_some();
        let ram_y = if has_gpu { ROW_RAM_GPU } else { ROW_RAM_ONLY };
        let ram_pct = f.ram_pct.clamp(0.0, 100.0);
        let ram_text = format!("{}%", ram_pct.round() as i32);
        self.text(
            pm,
            &ram_text,
            13.5,
            true,
            rgba(244, 247, 253, 250),
            ram_y,
            COL_X + COL_W,
            2,
            0.0,
        );
        self.bar_fill(pm, ram_pct, ram_y, (196, 181, 253), (139, 92, 246));

        let ram_gb = 1024.0 * 1024.0 * 1024.0;
        let ram_sub = format!(
            "{:.1} de {:.1} GB",
            f.ram_used as f64 / ram_gb,
            f.ram_total as f64 / ram_gb
        );
        self.text(
            pm,
            &ram_sub,
            9.5,
            false,
            rgba(118, 132, 156, 232),
            ram_y + BAR_DY + BAR_H + 12.0,
            COL_X,
            0,
            0.0,
        );

        if let Some(gpu) = f.gpu {
            let gpu_pct = gpu.clamp(0.0, 100.0);
            let gpu_text = format!("{}%", gpu_pct.round() as i32);
            self.text(
                pm,
                &gpu_text,
                13.5,
                true,
                rgba(244, 247, 253, 250),
                ROW_GPU,
                COL_X + COL_W,
                2,
                0.0,
            );
            self.bar_fill(pm, gpu_pct, ROW_GPU, (110, 231, 183), (16, 185, 129));
        }

        // (7) Red: subida y bajada.
        let up_text = fmt_rate(f.net_up.max(0.0));
        let down_text = fmt_rate(f.net_down.max(0.0));
        let value_color = rgba(214, 223, 238, 240);

        let up_aw = self.measure("↑", 11.5, true, 0.0);
        self.text(
            pm,
            &up_text,
            11.0,
            false,
            value_color,
            NET_Y,
            18.0 + up_aw + NET_GAP,
            0,
            0.0,
        );

        let down_aw = self.measure("↓", 11.5, true, 0.0);
        let down_vw = self.measure(&down_text, 11.0, false, 0.0);
        let start = NET_RIGHT - (down_aw + NET_GAP + down_vw);
        self.text(pm, "↓", 11.5, true, rgba(52, 211, 153, 255), NET_Y, start, 0, 0.0);
        self.text(
            pm,
            &down_text,
            11.0,
            false,
            value_color,
            NET_Y,
            start + down_aw + NET_GAP,
            0,
            0.0,
        );
    }

    /// Genera el fotograma completo y devuelve el mapa de bits (RGBA premultiplicado).
    pub fn render(&mut self, f: &Frame) -> &Pixmap {
        let key = CacheKey {
            opacity_milli: (f.opacity.clamp(0.0, 1.0) * 1000.0).round() as u32,
            gpu: f.gpu.is_some(),
        };
        let mut base = self.base.take().expect("base pixmap");
        if self.cache_key != Some(key) {
            base.data_mut().fill(0);
            self.draw_static(f, &mut base);
            self.cache_key = Some(key);
        }
        let mut frame = self.frame.take().expect("frame pixmap");
        frame.data_mut().copy_from_slice(base.data());
        self.draw_dynamic(f, &mut frame);
        self.base = Some(base);
        self.frame = Some(frame);
        self.frame.as_ref().expect("frame pixmap")
    }
}

/// Convierte el mapa de bits al formato de píxel X11 (BGRA premultiplicado,
/// con el orden de bytes nativo little-endian de los equipos x86).
pub fn pixmap_to_x11(pm: &Pixmap) -> Vec<u8> {
    let src = pm.data();
    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        // tiny-skia: RGBA premultiplicado -> X11: B, G, R, A en memoria (LSBFirst).
        out.push(px[2]);
        out.push(px[1]);
        out.push(px[0]);
        out.push(px[3]);
    }
    out
}

/// Convierte el mapa de bits a BGRX opaco (visual de 24 bits): compone sobre
/// el fondo oscuro del widget, por si el servidor X no ofrece visual ARGB de
/// 32 bits o la bandeja del sistema solo acepta iconos de 24 bits.
pub fn pixmap_to_x11_bgrx(pm: &Pixmap) -> Vec<u8> {
    let src = pm.data();
    let mut out = Vec::with_capacity(src.len());
    let (bg_r, bg_g, bg_b) = (13.0f32, 17.0f32, 27.0f32);
    for px in src.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        let r = (px[0] as f32 + bg_r * inv).clamp(0.0, 255.0).round() as u8;
        let g = (px[1] as f32 + bg_g * inv).clamp(0.0, 255.0).round() as u8;
        let b = (px[2] as f32 + bg_b * inv).clamp(0.0, 255.0).round() as u8;
        out.push(b);
        out.push(g);
        out.push(r);
        out.push(0);
    }
    out
}

// ---------------------------------------------------------------------------
// Formato y color
// ---------------------------------------------------------------------------

fn lerp_channel(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    (
        lerp_channel(a.0, b.0, t),
        lerp_channel(a.1, b.1, t),
        lerp_channel(a.2, b.2, t),
    )
}

/// El anillo pasa de cian a ámbar y de ámbar a rojo según la carga.
fn cpu_color(pct: f32) -> (u8, u8, u8) {
    const CYAN: (u8, u8, u8) = (56, 189, 248);
    const AMBER: (u8, u8, u8) = (251, 191, 36);
    const RED: (u8, u8, u8) = (248, 113, 113);
    if pct <= 65.0 {
        CYAN
    } else if pct <= 85.0 {
        lerp_rgb(CYAN, AMBER, (pct - 65.0) / 20.0)
    } else {
        lerp_rgb(AMBER, RED, (pct - 85.0) / 15.0)
    }
}

/// Formatea una tasa en bytes por segundo (B/s, KB/s, MB/s, GB/s).
pub fn fmt_rate(bytes: f64) -> String {
    let v = bytes.max(0.0);
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    if v < KB {
        format!("{:.0} B/s", v)
    } else if v < MB {
        format!("{:.1} KB/s", v / KB)
    } else if v < GB {
        format!("{:.1} MB/s", v / MB)
    } else {
        format!("{:.2} GB/s", v / GB)
    }
}
