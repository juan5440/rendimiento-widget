// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Dibujo del widget.
//!
//! Todo se pinta con GDI+ en un DIB de 32 bits con alfa premultiplicado
//! (aclarado suave, bordes redondeados, sombra y texto con antialiasing) y se
//! presenta con `UpdateLayeredWindow`, lo que da transparencia por píxel real
//! sin necesitar GPU ni un bucle de render continuo.
//!
//! Para que animar salga casi gratis, la capa estática (sombra, tarjeta,
//! título, etiquetas, pistas de barras, separador…) se dibuja una sola vez y
//! se guarda en memoria; cada fotograma empieza copiándola (`memcpy`) y solo
//! pinta encima los elementos que cambian. Las medidas de cada texto también
//! se memorizan por (fuente, texto), de modo que el bucle de dibujo no repite
//! `GdipMeasureString`.

use core::ffi::c_void;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::{null, null_mut};
use std::slice;

use crate::ffi::*;
use crate::gdiplus::*;
use crate::metrics::Battery;

// --- Geometría lógica (a 96 ppp). La ventana incluye 16 px de margen para la sombra.
const WIN_W: f32 = 332.0;
const WIN_H: f32 = 228.0;
const MARGIN: f32 = 16.0;
const CARD_W: f32 = 300.0;
const CARD_H: f32 = 196.0;
const CARD_R: f32 = 22.0;

// Columna derecha (coordenadas locales de tarjeta).
const COL_X: f32 = 122.0;
const COL_W: f32 = 160.0;
const BAR_H: f32 = 6.0;
const BAR_DY: f32 = 13.5;
const ROW_RAM_GPU: f32 = 62.0;
const ROW_RAM_ONLY: f32 = 77.5;
const ROW_GPU: f32 = 111.0;

// Fila de red.
const NET_Y: f32 = 167.5;
const NET_GAP: f32 = 5.0;
const NET_RIGHT: f32 = 282.0;

/// Valores que se pintan en un fotograma (ya interpolados por la animación).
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

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

fn rgb(c: (u8, u8, u8), a: u8) -> u32 {
    argb(a, c.0, c.1, c.2)
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

// ---------------------------------------------------------------------------
// Arranque de GDI+
// ---------------------------------------------------------------------------

pub struct GdiplusGuard {
    token: usize,
}

impl GdiplusGuard {
    pub fn new() -> Option<Self> {
        unsafe {
            let input = GdiplusStartupInput::default();
            let mut token: usize = 0;
            if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
                return None;
            }
            Some(Self { token })
        }
    }
}

impl Drop for GdiplusGuard {
    fn drop(&mut self) {
        unsafe {
            GdiplusShutdown(self.token);
        }
    }
}

// ---------------------------------------------------------------------------
// Tipografías
// ---------------------------------------------------------------------------

const SEMI_DISPLAY: &[(&str, i32)] = &[
    ("Segoe UI Variable Display Semibold", FONT_STYLE_REGULAR),
    ("Segoe UI Semibold", FONT_STYLE_REGULAR),
    ("Segoe UI", FONT_STYLE_BOLD),
    ("Arial", FONT_STYLE_BOLD),
];

const SEMI_TEXT: &[(&str, i32)] = &[
    ("Segoe UI Variable Text Semibold", FONT_STYLE_REGULAR),
    ("Segoe UI Semibold", FONT_STYLE_REGULAR),
    ("Segoe UI", FONT_STYLE_BOLD),
    ("Arial", FONT_STYLE_BOLD),
];

const TEXT: &[(&str, i32)] = &[
    ("Segoe UI Variable Text", FONT_STYLE_REGULAR),
    ("Segoe UI", FONT_STYLE_REGULAR),
    ("Arial", FONT_STYLE_REGULAR),
];

struct Fonts {
    title: *mut GpFont,
    header: *mut GpFont,
    label: *mut GpFont,
    sub: *mut GpFont,
    value: *mut GpFont,
    ring_big: *mut GpFont,
    ring_label: *mut GpFont,
    net_arrow: *mut GpFont,
    net_value: *mut GpFont,
}

unsafe fn make_font(candidates: &[(&str, i32)], size: f32) -> *mut GpFont {
    for (name, style) in candidates {
        let wname = wide(name);
        let mut family: *mut GpFontFamily = null_mut();
        let st = GdipCreateFontFamilyFromName(wname.as_ptr(), null_mut(), &mut family);
        if st == 0 && !family.is_null() {
            let mut font: *mut GpFont = null_mut();
            let st = GdipCreateFont(family, size, *style, UNIT_PIXEL, &mut font);
            GdipDeleteFontFamily(family);
            if st == 0 && !font.is_null() {
                return font;
            }
        }
    }
    null_mut()
}

impl Fonts {
    unsafe fn new() -> Self {
        Self {
            title: make_font(SEMI_DISPLAY, 10.0),
            header: make_font(SEMI_TEXT, 10.5),
            label: make_font(TEXT, 11.5),
            sub: make_font(TEXT, 9.5),
            value: make_font(SEMI_DISPLAY, 13.5),
            ring_big: make_font(SEMI_DISPLAY, 23.0),
            ring_label: make_font(SEMI_DISPLAY, 8.6),
            net_arrow: make_font(SEMI_TEXT, 11.5),
            net_value: make_font(TEXT, 11.0),
        }
    }

    unsafe fn destroy(&mut self) {
        for f in [
            self.title,
            self.header,
            self.label,
            self.sub,
            self.value,
            self.ring_big,
            self.ring_label,
            self.net_arrow,
            self.net_value,
        ] {
            if !f.is_null() {
                GdipDeleteFont(f);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Renderer
// ---------------------------------------------------------------------------

/// Clave de la capa estática en caché: solo cambia con la opacidad o cuando
/// aparece/desaparece la fila de GPU.
#[derive(Clone, Copy, PartialEq, Eq)]
struct CacheKey {
    opacity_milli: u32,
    gpu: bool,
}

pub struct Renderer {
    hwnd: HWND,
    mem_dc: HDC,
    hbmp: HBITMAP,
    old_bmp: HGDIOBJ,
    bits: *mut u32,
    width: i32,
    height: i32,
    pub scale: f32,
    bitmap: *mut GpBitmap,
    graphics: *mut GpGraphics,
    fmt: *mut GpStringFormat,
    fonts: Fonts,
    /// Capa estática (píxeles premultiplicados del tamaño de la ventana).
    cache: Vec<u32>,
    cache_key: Option<CacheKey>,
    /// Métricas memorizadas por (fuente, texto): (bbox.Y, alto, ancho).
    metrics: RefCell<HashMap<(*mut c_void, String), (f32, f32, f32)>>,
}

impl Renderer {
    /// Crea la superficie de dibujo para una ventana y un DPI dados.
    pub unsafe fn new(hwnd: HWND, dpi: u32) -> Option<Self> {
        let scale = (dpi.max(48) as f32) / 96.0;
        let (width, height) = window_pixels(scale);

        let screen_dc = GetDC(null_mut());
        if screen_dc.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width;
        bmi.bmiHeader.biHeight = -height; // de arriba hacia abajo
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        ReleaseDC(null_mut(), screen_dc);

        if mem_dc.is_null() || hbmp.is_null() || bits.is_null() {
            if !hbmp.is_null() {
                DeleteObject(hbmp);
            }
            if !mem_dc.is_null() {
                DeleteDC(mem_dc);
            }
            return None;
        }
        let old_bmp = SelectObject(mem_dc, hbmp);

        let mut bitmap: *mut GpBitmap = null_mut();
        if GdipCreateBitmapFromScan0(
            width,
            height,
            width * 4,
            PIXEL_FORMAT_32BPP_PARGB,
            bits as *mut u8,
            &mut bitmap,
        ) != 0
            || bitmap.is_null()
        {
            SelectObject(mem_dc, old_bmp);
            DeleteObject(hbmp);
            DeleteDC(mem_dc);
            return None;
        }

        let mut graphics: *mut GpGraphics = null_mut();
        if GdipGetImageGraphicsContext(bitmap as *mut GpImage, &mut graphics) != 0
            || graphics.is_null()
        {
            GdipDisposeImage(bitmap as *mut GpImage);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(hbmp);
            DeleteDC(mem_dc);
            return None;
        }

        GdipSetSmoothingMode(graphics, SMOOTHING_ANTIALIAS);
        GdipSetPixelOffsetMode(graphics, PIXEL_OFFSET_HIGH_QUALITY);
        GdipSetTextRenderingHint(graphics, TEXT_RENDERING_ANTIALIAS);

        let mut fmt: *mut GpStringFormat = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        if !fmt.is_null() {
            GdipSetStringFormatFlags(fmt, STRING_FORMAT_NO_WRAP | STRING_FORMAT_NO_CLIP);
            GdipSetStringFormatAlign(fmt, ALIGN_NEAR);
            GdipSetStringFormatLineAlign(fmt, ALIGN_NEAR);
        }

        Some(Self {
            hwnd,
            mem_dc,
            hbmp,
            old_bmp,
            bits: bits as *mut u32,
            width,
            height,
            scale,
            bitmap,
            graphics,
            fmt,
            fonts: Fonts::new(),
            cache: Vec::new(),
            cache_key: None,
            metrics: RefCell::new(HashMap::new()),
        })
    }

    /// Envía el mapa de bits a la ventana por capas (sin mover ni redimensionar).
    pub unsafe fn present(&self) {
        let size = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };
        UpdateLayeredWindow(
            self.hwnd,
            null_mut(),
            null(),
            &size,
            self.mem_dc,
            &src,
            0,
            &blend,
            ULW_ALPHA,
        );
    }

    // --- Utilidades de dibujo ------------------------------------------------

    unsafe fn solid_brush(&self, color: u32) -> *mut GpSolidFill {
        let mut b: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut b) != 0 {
            return null_mut();
        }
        b
    }

    unsafe fn fill_path(&self, path: *mut GpPath, color: u32) {
        let b = self.solid_brush(color);
        if !b.is_null() {
            GdipFillPath(self.graphics, b, path);
            GdipDeleteBrush(b);
        }
    }

    unsafe fn fill_gradient(&self, path: *mut GpPath, rect: RectF, c1: u32, c2: u32, mode: i32) {
        let mut brush: *mut GpLineGradient = null_mut();
        if GdipCreateLineBrushFromRect(&rect, c1, c2, mode, WRAP_TILE, &mut brush) == 0
            && !brush.is_null()
        {
            GdipFillPath(self.graphics, brush, path);
            GdipDeleteBrush(brush);
        }
    }

    unsafe fn stroke_path(&self, path: *mut GpPath, color: u32, width: f32, round_caps: bool) {
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
            if round_caps {
                GdipSetPenStartCap(pen, LINE_CAP_ROUND);
                GdipSetPenEndCap(pen, LINE_CAP_ROUND);
                GdipSetPenLineJoin(pen, LINE_JOIN_ROUND);
            }
            GdipDrawPath(self.graphics, pen, path);
            GdipDeletePen(pen);
        }
    }

    /// Halo radial suave (color en el centro -> transparente en el borde).
    unsafe fn glow(&self, cx: f32, cy: f32, rx: f32, ry: f32, center: u32, edge: u32) {
        let p = path_ellipse(cx, cy, rx, ry);
        let mut brush: *mut GpPathGradient = null_mut();
        if GdipCreatePathGradientFromPath(p, &mut brush) == 0 && !brush.is_null() {
            GdipSetPathGradientCenterColor(brush, center);
            let colors = [edge];
            let mut count: i32 = 1;
            GdipSetPathGradientSurroundColorsWithCount(brush, colors.as_ptr(), &mut count);
            let pt = PointF { X: cx, Y: cy };
            GdipSetPathGradientCenterPoint(brush, &pt);
            GdipFillPath(self.graphics, brush, p);
            GdipDeleteBrush(brush);
        }
        GdipDeletePath(p);
    }

    // --- Texto ---------------------------------------------------------------

    /// Mide un texto sin caché. Devuelve (bbox.Y, bbox.Height, bbox.Width) con
    /// el origen del rectángulo de composición en (0, 0).
    unsafe fn measure_raw(&self, text: &str, font: *mut GpFont) -> (f32, f32, f32) {
        if font.is_null() || text.is_empty() || self.fmt.is_null() {
            return (0.0, 0.0, 0.0);
        }
        let w = utf16(text);
        let mrect = RectF {
            X: 0.0,
            Y: 0.0,
            Width: 2000.0,
            Height: 500.0,
        };
        let mut bbox = RectF::default();
        let mut fitted: i32 = 0;
        let mut lines: i32 = 0;
        GdipSetStringFormatAlign(self.fmt, ALIGN_NEAR);
        GdipSetStringFormatLineAlign(self.fmt, ALIGN_NEAR);
        GdipMeasureString(
            self.graphics,
            w.as_ptr(),
            w.len() as i32,
            font,
            &mrect,
            self.fmt,
            &mut bbox,
            &mut fitted,
            &mut lines,
        );
        (bbox.Y, bbox.Height, bbox.Width)
    }

    /// Métricas memorizadas por (fuente, texto). Tras el primer cálculo, todos
    /// los fotogramas siguientes evitan `GdipMeasureString`.
    unsafe fn metrics(&self, font: *mut GpFont, text: &str) -> (f32, f32, f32) {
        let key = (font as *mut c_void, text.to_string());
        if let Some(&m) = self.metrics.borrow().get(&key) {
            return m;
        }
        let m = self.measure_raw(text, font);
        self.metrics.borrow_mut().insert(key, m);
        m
    }

    unsafe fn measure_width(&self, text: &str, font: *mut GpFont) -> f32 {
        self.metrics(font, text).2
    }

    /// Dibuja texto centrado verticalmente en `center_y`.
    /// `x` es el borde izquierdo, el centro o el borde derecho según `align`.
    /// Devuelve el ancho medido del texto.
    unsafe fn text_at(
        &self,
        text: &str,
        font: *mut GpFont,
        color: u32,
        x: f32,
        center_y: f32,
        align: i32,
    ) -> f32 {
        if font.is_null() || text.is_empty() || self.fmt.is_null() {
            return 0.0;
        }
        let (by, bh, bw) = self.metrics(font, text);
        let w = utf16(text);
        let rx = match align {
            ALIGN_CENTER => x - 1000.0,
            ALIGN_FAR => x - 2000.0,
            _ => x,
        };
        let rect = RectF {
            X: rx,
            Y: center_y - by - bh * 0.5,
            Width: 2000.0,
            Height: 500.0,
        };
        GdipSetStringFormatAlign(self.fmt, align);
        GdipSetStringFormatLineAlign(self.fmt, ALIGN_NEAR);
        let brush = self.solid_brush(color);
        if !brush.is_null() {
            GdipDrawString(
                self.graphics,
                w.as_ptr(),
                w.len() as i32,
                font,
                &rect,
                self.fmt,
                brush,
            );
            GdipDeleteBrush(brush);
        }
        bw
    }

    /// Texto con espaciado entre letras (rótulos pequeños en mayúsculas).
    /// Solo se usa en la capa estática, así que puede medir sin caché.
    unsafe fn text_tracked(
        &self,
        text: &str,
        font: *mut GpFont,
        color: u32,
        x: f32,
        center_y: f32,
        tracking: f32,
        align: i32,
    ) {
        if font.is_null() || text.is_empty() || self.fmt.is_null() {
            return;
        }
        let chars: Vec<char> = text.chars().collect();
        let mut parts: Vec<Vec<u16>> = Vec::with_capacity(chars.len());
        let mut widths: Vec<f32> = Vec::with_capacity(chars.len());
        for ch in &chars {
            let mut buf = [0u16; 4];
            let enc = ch.encode_utf16(&mut buf);
            let (_, _, w) = self.measure_raw(&String::from_utf16_lossy(enc), font);
            parts.push(enc.to_vec());
            widths.push(w);
        }
        let total: f32 =
            widths.iter().sum::<f32>() + tracking * (chars.len().saturating_sub(1)) as f32;
        let mut pen_x = match align {
            ALIGN_CENTER => x - total * 0.5,
            ALIGN_FAR => x - total,
            _ => x,
        };

        let brush = self.solid_brush(color);
        if brush.is_null() {
            return;
        }
        let mrect = RectF {
            X: 0.0,
            Y: 0.0,
            Width: 2000.0,
            Height: 500.0,
        };
        for (part, w) in parts.iter().zip(widths.iter()) {
            let mut bbox = RectF::default();
            let mut fitted: i32 = 0;
            let mut lines: i32 = 0;
            GdipSetStringFormatAlign(self.fmt, ALIGN_NEAR);
            GdipSetStringFormatLineAlign(self.fmt, ALIGN_NEAR);
            GdipMeasureString(
                self.graphics,
                part.as_ptr(),
                part.len() as i32,
                font,
                &mrect,
                self.fmt,
                &mut bbox,
                &mut fitted,
                &mut lines,
            );
            let rect = RectF {
                X: pen_x,
                Y: center_y - bbox.Y - bbox.Height * 0.5,
                Width: *w + 40.0,
                Height: 500.0,
            };
            GdipDrawString(
                self.graphics,
                part.as_ptr(),
                part.len() as i32,
                font,
                &rect,
                self.fmt,
                brush,
            );
            pen_x += *w + tracking;
        }
        GdipDeleteBrush(brush);
    }

    // --- Piezas del widget ---------------------------------------------------

    unsafe fn battery_icon(&self, x: f32, cy: f32, pct: f32, charging: bool) {
        let (iw, ih) = (21.0f32, 11.0f32);
        let iy = cy - ih * 0.5;
        let outline = argb(215, 198, 208, 226);

        // Cuerpo
        let p = path_round_rect(x, iy, iw, ih, 3.2);
        self.stroke_path(p, outline, 1.25, false);
        GdipDeletePath(p);

        // Terminal
        let p = path_round_rect(x + iw + 1.2, cy - 2.4, 2.2, 4.8, 1.1);
        self.fill_path(p, outline);
        GdipDeletePath(p);

        // Relleno según carga
        let inner_w = iw - 5.0;
        let fw = (inner_w * (pct / 100.0).clamp(0.0, 1.0)).clamp(0.0, inner_w);
        if fw > 0.2 {
            let w = fw.max(1.8);
            let color = if charging {
                argb(255, 52, 211, 153)
            } else if pct <= 20.0 {
                argb(255, 248, 113, 113)
            } else {
                argb(255, 226, 232, 240)
            };
            let p = path_round_rect(x + 2.5, iy + 2.5, w, ih - 5.0, 1.2);
            self.fill_path(p, color);
            GdipDeletePath(p);
        }
    }

    /// Pista (fondo) de una barra. Es estática: se pinta en la capa en caché.
    unsafe fn bar_track(&self, label_y: f32) {
        let bar_y = label_y + BAR_DY;
        let track = path_round_rect(COL_X, bar_y, COL_W, BAR_H, BAR_H * 0.5);
        self.fill_path(track, argb(22, 255, 255, 255));
        GdipDeletePath(track);
    }

    /// Relleno degradado de una barra (parte dinámica).
    unsafe fn bar_fill(&self, pct: f32, label_y: f32, light: (u8, u8, u8), dark: (u8, u8, u8)) {
        let pct = pct.clamp(0.0, 100.0);
        let bar_y = label_y + BAR_DY;
        let fw = (COL_W * pct / 100.0).clamp(0.0, COL_W);
        if fw > 0.05 {
            let w = fw.max(BAR_H);
            let fill = path_round_rect(COL_X, bar_y, w, BAR_H, BAR_H * 0.5);
            let rect = RectF {
                X: COL_X,
                Y: bar_y,
                Width: COL_W,
                Height: BAR_H,
            };
            self.fill_gradient(
                fill,
                rect,
                rgb(light, 255),
                rgb(dark, 255),
                GRADIENT_HORIZONTAL,
            );
            GdipDeletePath(fill);
        }
    }

    // --- Capa estática -------------------------------------------------------

    /// Se dibuja una sola vez por (DPI, opacidad, presencia de GPU). Al volver
    /// deja la transformación de mundo en coordenadas locales de tarjeta.
    unsafe fn draw_static(&self, f: &Frame) {
        let g = self.graphics;
        let has_gpu = f.gpu.is_some();

        // (1) Sombra suave: capas concéntricas de alfa decreciente.
        let layers = 14;
        for i in 0..layers {
            let k = i as f32;
            let spread = 14.0 - k;
            let alpha = (1.4 + k * 0.42).round() as u8;
            let p = path_round_rect(
                MARGIN - spread,
                MARGIN - spread + 3.0,
                CARD_W + spread * 2.0,
                CARD_H + spread * 2.0,
                CARD_R + spread,
            );
            self.fill_path(p, argb(alpha, 0, 0, 0));
            GdipDeletePath(p);
        }

        // A partir de aquí trabajamos en coordenadas locales de la tarjeta.
        GdipTranslateWorldTransform(g, MARGIN, MARGIN, MATRIX_ORDER_APPEND);

        // (2) Tarjeta de cristal oscuro.
        let op = f.opacity.clamp(0.0, 1.0);
        let card = path_round_rect(0.0, 0.0, CARD_W, CARD_H, CARD_R);
        let card_rect = RectF {
            X: 0.0,
            Y: 0.0,
            Width: CARD_W,
            Height: CARD_H,
        };
        let a_top = (236.0 * op).round().clamp(0.0, 255.0) as u8;
        let a_bot = (232.0 * op).round().clamp(0.0, 255.0) as u8;
        self.fill_gradient(
            card,
            card_rect,
            argb(a_top, 40, 51, 76),
            argb(a_bot, 13, 17, 27),
            GRADIENT_FORWARD_DIAGONAL,
        );

        // Halos de color muy tenues, recortados a la tarjeta.
        GdipSetClipPath(g, card, COMBINE_REPLACE);
        self.glow(
            66.0,
            96.0,
            102.0,
            90.0,
            argb(46, 56, 189, 248),
            argb(0, 56, 189, 248),
        );
        self.glow(
            250.0,
            184.0,
            112.0,
            94.0,
            argb(36, 139, 92, 246),
            argb(0, 139, 92, 246),
        );
        GdipResetClip(g);

        // Borde con brillo superior.
        let border = path_round_rect(0.5, 0.5, CARD_W - 1.0, CARD_H - 1.0, CARD_R - 0.5);
        let mut bgrad: *mut GpLineGradient = null_mut();
        if GdipCreateLineBrushFromRect(
            &card_rect,
            argb(96, 255, 255, 255),
            argb(16, 255, 255, 255),
            GRADIENT_FORWARD_DIAGONAL,
            WRAP_TILE,
            &mut bgrad,
        ) == 0
            && !bgrad.is_null()
        {
            let mut pen: *mut GpPen = null_mut();
            if GdipCreatePen2(bgrad, 1.0, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
                GdipDrawPath(g, pen, border);
                GdipDeletePen(pen);
            }
            GdipDeleteBrush(bgrad);
        }
        GdipDeletePath(border);
        GdipDeletePath(card);

        // (3) Cabecera: punto, título (batería se pinta aparte, es dinámica).
        let dot_glow = path_ellipse(21.0, 24.5, 6.5, 6.5);
        self.fill_path(dot_glow, argb(42, 56, 189, 248));
        GdipDeletePath(dot_glow);
        let dot = path_ellipse(21.0, 24.5, 2.7, 2.7);
        self.fill_path(dot, argb(255, 125, 226, 252));
        GdipDeletePath(dot);

        self.text_tracked(
            "RENDIMIENTO",
            self.fonts.title,
            argb(230, 150, 164, 190),
            31.0,
            24.5,
            0.9,
            ALIGN_NEAR,
        );

        // (4) Anillo de CPU: solo la pista y el rótulo (el arco es dinámico).
        let (cx, cy, r, pw) = (60.0f32, 92.0f32, 38.0f32, 7.5f32);
        let track = path_circle(cx, cy, r);
        self.stroke_path(track, argb(24, 255, 255, 255), pw, false);
        GdipDeletePath(track);
        self.text_tracked(
            "CPU",
            self.fonts.ring_label,
            argb(255, 138, 152, 178),
            cx,
            108.5,
            1.4,
            ALIGN_CENTER,
        );

        // (5) Etiquetas y pistas de la columna derecha.
        let ram_y = if has_gpu { ROW_RAM_GPU } else { ROW_RAM_ONLY };
        self.text_at(
            "Memoria",
            self.fonts.label,
            argb(232, 170, 181, 202),
            COL_X,
            ram_y,
            ALIGN_NEAR,
        );
        self.bar_track(ram_y);
        if has_gpu {
            self.text_at(
                "GPU",
                self.fonts.label,
                argb(232, 170, 181, 202),
                COL_X,
                ROW_GPU,
                ALIGN_NEAR,
            );
            self.bar_track(ROW_GPU);
        }

        // (6) Separador.
        let sep = path_round_rect(18.0, 148.0, 264.0, 1.2, 0.6);
        self.fill_path(sep, argb(20, 255, 255, 255));
        GdipDeletePath(sep);

        // (7) Flecha de subida (posición fija; el valor va a su derecha).
        self.text_at(
            "↑",
            self.fonts.net_arrow,
            argb(255, 56, 189, 248),
            18.0,
            NET_Y,
            ALIGN_NEAR,
        );
    }

    // --- Capa dinámica -------------------------------------------------------

    unsafe fn draw_dynamic(&self, f: &Frame) {
        // (4) Arco de CPU y porcentaje central.
        let (cx, cy, r, pw) = (60.0f32, 92.0f32, 38.0f32, 7.5f32);
        let cpu = f.cpu.clamp(0.0, 100.0);
        let (cr, cg, cb) = cpu_color(cpu);
        let sweep = cpu * 3.6;
        if sweep > 0.35 {
            let arc = path_arc(cx, cy, r, -90.0, sweep);
            self.stroke_path(arc, argb(46, cr, cg, cb), 13.0, true);
            self.stroke_path(arc, argb(255, cr, cg, cb), pw, true);
            GdipDeletePath(arc);
        }
        let cpu_text = format!("{}%", cpu.round() as i32);
        self.text_at(
            &cpu_text,
            self.fonts.ring_big,
            argb(252, 246, 249, 255),
            cx,
            86.5,
            ALIGN_CENTER,
        );

        // (3b) Batería (icono + texto), alineada al borde derecho de la tarjeta.
        if let Some(b) = f.battery {
            let pct = b.percent.clamp(0.0, 100.0);
            let label = if b.charging {
                format!("Cargando · {}%", pct.round() as i32)
            } else {
                format!("{}%", pct.round() as i32)
            };
            let tw = self.text_at(
                &label,
                self.fonts.header,
                argb(235, 214, 222, 238),
                NET_RIGHT,
                24.5,
                ALIGN_FAR,
            );
            let icon_x = NET_RIGHT - tw - 5.0 - 24.5;
            self.battery_icon(icon_x, 24.5, pct, b.charging);
        }

        // (5) Columna derecha: valores, rellenos y subtexto de memoria.
        let has_gpu = f.gpu.is_some();
        let ram_y = if has_gpu { ROW_RAM_GPU } else { ROW_RAM_ONLY };

        let ram_pct = f.ram_pct.clamp(0.0, 100.0);
        let ram_text = format!("{}%", ram_pct.round() as i32);
        self.text_at(
            &ram_text,
            self.fonts.value,
            argb(250, 244, 247, 253),
            COL_X + COL_W,
            ram_y,
            ALIGN_FAR,
        );
        self.bar_fill(ram_pct, ram_y, (196, 181, 253), (139, 92, 246));

        let ram_gb = 1024.0 * 1024.0 * 1024.0;
        let ram_sub = format!(
            "{:.1} de {:.1} GB",
            f.ram_used as f64 / ram_gb,
            f.ram_total as f64 / ram_gb
        );
        self.text_at(
            &ram_sub,
            self.fonts.sub,
            argb(232, 118, 132, 156),
            COL_X,
            ram_y + BAR_DY + BAR_H + 12.0,
            ALIGN_NEAR,
        );

        if let Some(gpu) = f.gpu {
            let gpu_pct = gpu.clamp(0.0, 100.0);
            let gpu_text = format!("{}%", gpu_pct.round() as i32);
            self.text_at(
                &gpu_text,
                self.fonts.value,
                argb(250, 244, 247, 253),
                COL_X + COL_W,
                ROW_GPU,
                ALIGN_FAR,
            );
            self.bar_fill(gpu_pct, ROW_GPU, (110, 231, 183), (16, 185, 129));
        }

        // (7) Red: valor de subida y flecha + valor de bajada.
        let up_text = fmt_rate(f.net_up.max(0.0));
        let down_text = fmt_rate(f.net_down.max(0.0));
        let value_color = argb(240, 214, 223, 238);

        let up_aw = self.measure_width("↑", self.fonts.net_arrow);
        self.text_at(
            &up_text,
            self.fonts.net_value,
            value_color,
            18.0 + up_aw + NET_GAP,
            NET_Y,
            ALIGN_NEAR,
        );

        let down_aw = self.measure_width("↓", self.fonts.net_arrow);
        let down_vw = self.measure_width(&down_text, self.fonts.net_value);
        let start = NET_RIGHT - (down_aw + NET_GAP + down_vw);
        self.text_at(
            "↓",
            self.fonts.net_arrow,
            argb(255, 52, 211, 153),
            start,
            NET_Y,
            ALIGN_NEAR,
        );
        self.text_at(
            &down_text,
            self.fonts.net_value,
            value_color,
            start + down_aw + NET_GAP,
            NET_Y,
            ALIGN_NEAR,
        );
    }

    // --- Fotograma completo --------------------------------------------------

    pub unsafe fn draw(&mut self, f: &Frame) {
        let g = self.graphics;
        if g.is_null() {
            return;
        }
        GdipResetWorldTransform(g);
        GdipResetClip(g);
        GdipScaleWorldTransform(g, self.scale, self.scale, MATRIX_ORDER_APPEND);

        let key = CacheKey {
            opacity_milli: (f.opacity.clamp(0.0, 1.0) * 1000.0).round() as u32,
            gpu: f.gpu.is_some(),
        };
        let n = (self.width * self.height) as usize;
        if self.cache_key != Some(key) {
            // Regenerar la capa estática (solo ocurre al cambiar opacidad/GPU/DPI).
            GdipGraphicsClear(g, 0);
            self.draw_static(f);
            self.cache.clear();
            self.cache.extend_from_slice(slice::from_raw_parts(self.bits, n));
            self.cache_key = Some(key);

            GdipResetWorldTransform(g);
            GdipResetClip(g);
            GdipScaleWorldTransform(g, self.scale, self.scale, MATRIX_ORDER_APPEND);
        }

        // Restaurar la capa estática y pintar encima solo lo que cambia.
        core::ptr::copy_nonoverlapping(self.cache.as_ptr(), self.bits, n);
        GdipTranslateWorldTransform(g, MARGIN, MARGIN, MATRIX_ORDER_APPEND);
        self.draw_dynamic(f);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            self.fonts.destroy();
            if !self.fmt.is_null() {
                GdipDeleteStringFormat(self.fmt);
            }
            if !self.graphics.is_null() {
                GdipDeleteGraphics(self.graphics);
            }
            if !self.bitmap.is_null() {
                GdipDisposeImage(self.bitmap as *mut GpImage);
            }
            if !self.mem_dc.is_null() && !self.old_bmp.is_null() {
                SelectObject(self.mem_dc, self.old_bmp);
            }
            if !self.hbmp.is_null() {
                DeleteObject(self.hbmp);
            }
            if !self.mem_dc.is_null() {
                DeleteDC(self.mem_dc);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Rutas (trazados GDI+)
// ---------------------------------------------------------------------------

unsafe fn new_path() -> *mut GpPath {
    let mut p: *mut GpPath = null_mut();
    GdipCreatePath(FILL_MODE_WINDING, &mut p);
    p
}

unsafe fn path_round_rect(x: f32, y: f32, w: f32, h: f32, radius: f32) -> *mut GpPath {
    let p = new_path();
    if p.is_null() {
        return p;
    }
    if w <= 0.0 || h <= 0.0 {
        return p;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.01 {
        GdipAddPathRectangle(p, x, y, w, h);
        GdipClosePathFigure(p);
        return p;
    }
    let d = 2.0 * r;
    // Esquinas: superior izquierda, superior derecha, inferior derecha, inferior izquierda.
    GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
    GdipAddPathLine(p, x + r, y, x + w - r, y);
    GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathLine(p, x + w, y + r, x + w, y + h - r);
    GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathLine(p, x + w - r, y + h, x + r, y + h);
    GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
    GdipAddPathLine(p, x, y + h - r, x, y + r);
    GdipClosePathFigure(p);
    p
}

unsafe fn path_circle(cx: f32, cy: f32, r: f32) -> *mut GpPath {
    let p = new_path();
    if !p.is_null() {
        GdipAddPathEllipse(p, cx - r, cy - r, r * 2.0, r * 2.0);
        GdipClosePathFigure(p);
    }
    p
}

unsafe fn path_ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> *mut GpPath {
    let p = new_path();
    if !p.is_null() {
        GdipAddPathEllipse(p, cx - rx, cy - ry, rx * 2.0, ry * 2.0);
        GdipClosePathFigure(p);
    }
    p
}

unsafe fn path_arc(cx: f32, cy: f32, r: f32, start: f32, sweep: f32) -> *mut GpPath {
    let p = new_path();
    if !p.is_null() {
        GdipAddPathArc(p, cx - r, cy - r, r * 2.0, r * 2.0, start, sweep);
    }
    p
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
