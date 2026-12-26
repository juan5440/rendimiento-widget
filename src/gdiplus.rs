// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
//! Envoltorio mínimo de la API plana de GDI+ (dibujo con antialiasing real
//! y canal alfa sobre un mapa de bits de 32 bits premultiplicado).
//!
//! `gdiplus.dll` se carga de forma dinámica (`LoadLibraryW` + `GetProcAddress`)
//! para no depender de bibliotecas de importación que el toolchain GNU de Rust
//! no incluye.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use core::ffi::c_void;

pub type GpStatus = i32;
pub type GpGraphics = c_void;
pub type GpBitmap = c_void;
pub type GpImage = c_void;
pub type GpBrush = c_void;
pub type GpSolidFill = c_void;
pub type GpLineGradient = c_void;
pub type GpPathGradient = c_void;
pub type GpPen = c_void;
pub type GpPath = c_void;
pub type GpFontFamily = c_void;
pub type GpFont = c_void;
pub type GpStringFormat = c_void;

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: u32,
    pub DebugEventCallback: *const c_void,
    pub SuppressBackgroundThread: i32,
    pub SuppressExternalCodecs: i32,
}

impl Default for GdiplusStartupInput {
    fn default() -> Self {
        Self {
            GdiplusVersion: 1,
            DebugEventCallback: core::ptr::null(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        }
    }
}

#[repr(C)]
pub struct GdiplusStartupOutput {
    pub NotificationHook: *const c_void,
    pub NotificationUnhook: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RectF {
    pub X: f32,
    pub Y: f32,
    pub Width: f32,
    pub Height: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PointF {
    pub X: f32,
    pub Y: f32,
}

// --- Enumeraciones / constantes --------------------------------------------

pub const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;

pub const SMOOTHING_ANTIALIAS: i32 = 4;
pub const PIXEL_OFFSET_HIGH_QUALITY: i32 = 2;
pub const TEXT_RENDERING_ANTIALIAS: i32 = 4;

pub const UNIT_PIXEL: i32 = 2;

pub const FILL_MODE_WINDING: i32 = 1;

pub const LINE_CAP_ROUND: i32 = 2;
pub const LINE_JOIN_ROUND: i32 = 2;

pub const ALIGN_NEAR: i32 = 0;
pub const ALIGN_CENTER: i32 = 1;
pub const ALIGN_FAR: i32 = 2;

pub const STRING_FORMAT_NO_WRAP: i32 = 0x1000;
pub const STRING_FORMAT_NO_CLIP: i32 = 0x4000;

pub const GRADIENT_HORIZONTAL: i32 = 0;
pub const GRADIENT_FORWARD_DIAGONAL: i32 = 2;
/// `GpWrapMode::Tile`. La DLL real de GDI+ rechaza `WrapModeClamp` (4) con
/// `InvalidParameter` en `GdipCreateLineBrushFromRect`, así que usamos `Tile`.
pub const WRAP_TILE: i32 = 0;

pub const COMBINE_REPLACE: i32 = 0;

pub const MATRIX_ORDER_APPEND: i32 = 1;

pub const FONT_STYLE_REGULAR: i32 = 0;
pub const FONT_STYLE_BOLD: i32 = 1;

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn gdiplus_structs() {
        assert_eq!(core::mem::size_of::<GdiplusStartupInput>(), 24);
        assert_eq!(core::mem::size_of::<GdiplusStartupOutput>(), 16);
        assert_eq!(core::mem::size_of::<RectF>(), 16);
        assert_eq!(core::mem::size_of::<PointF>(), 8);
    }
}

crate::ffi::define_api!(GdiplusApi, "gdiplus.dll", GDI_API, gdiplus_api, {
    // Ciclo de vida
    GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut GdiplusStartupOutput) -> GpStatus;
    GdiplusShutdown(token: usize) -> ();

    // Mapas de bits y contextos
    GdipCreateBitmapFromScan0(width: i32, height: i32, stride: i32, format: i32, scan0: *mut u8, bitmap: *mut *mut GpBitmap) -> GpStatus;
    GdipDisposeImage(image: *mut GpImage) -> GpStatus;
    GdipGetImageGraphicsContext(image: *mut GpImage, graphics: *mut *mut GpGraphics) -> GpStatus;
    GdipDeleteGraphics(graphics: *mut GpGraphics) -> GpStatus;
    GdipGraphicsClear(graphics: *mut GpGraphics, color: u32) -> GpStatus;

    // Estado del contexto
    GdipSetSmoothingMode(graphics: *mut GpGraphics, smoothingMode: i32) -> GpStatus;
    GdipSetPixelOffsetMode(graphics: *mut GpGraphics, pixelOffsetMode: i32) -> GpStatus;
    GdipSetTextRenderingHint(graphics: *mut GpGraphics, mode: i32) -> GpStatus;

    // Transformaciones y recorte
    GdipResetWorldTransform(graphics: *mut GpGraphics) -> GpStatus;
    GdipScaleWorldTransform(graphics: *mut GpGraphics, sx: f32, sy: f32, order: i32) -> GpStatus;
    GdipTranslateWorldTransform(graphics: *mut GpGraphics, dx: f32, dy: f32, order: i32) -> GpStatus;
    GdipSetClipPath(graphics: *mut GpGraphics, path: *mut GpPath, combineMode: i32) -> GpStatus;
    GdipResetClip(graphics: *mut GpGraphics) -> GpStatus;

    // Pinceles
    GdipCreateSolidFill(color: u32, brush: *mut *mut GpSolidFill) -> GpStatus;
    GdipDeleteBrush(brush: *mut GpBrush) -> GpStatus;
    GdipCreateLineBrushFromRect(rect: *const RectF, color1: u32, color2: u32, mode: i32, wrapMode: i32, lineGradient: *mut *mut GpLineGradient) -> GpStatus;
    GdipCreatePathGradientFromPath(path: *mut GpPath, polyGradient: *mut *mut GpPathGradient) -> GpStatus;
    GdipSetPathGradientCenterColor(brush: *mut GpPathGradient, argb: u32) -> GpStatus;
    GdipSetPathGradientSurroundColorsWithCount(brush: *mut GpPathGradient, color: *const u32, count: *mut i32) -> GpStatus;
    GdipSetPathGradientCenterPoint(brush: *mut GpPathGradient, point: *const PointF) -> GpStatus;

    // Plumas
    GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    GdipCreatePen2(brush: *mut GpBrush, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    GdipSetPenStartCap(pen: *mut GpPen, startCap: i32) -> GpStatus;
    GdipSetPenEndCap(pen: *mut GpPen, endCap: i32) -> GpStatus;
    GdipSetPenLineJoin(pen: *mut GpPen, lineJoin: i32) -> GpStatus;
    GdipDeletePen(pen: *mut GpPen) -> GpStatus;

    // Trazados
    GdipCreatePath(brushMode: i32, path: *mut *mut GpPath) -> GpStatus;
    GdipDeletePath(path: *mut GpPath) -> GpStatus;
    GdipAddPathArc(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32, startAngle: f32, sweepAngle: f32) -> GpStatus;
    GdipAddPathLine(path: *mut GpPath, x1: f32, y1: f32, x2: f32, y2: f32) -> GpStatus;
    GdipAddPathEllipse(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    GdipAddPathRectangle(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    GdipClosePathFigure(path: *mut GpPath) -> GpStatus;

    // Dibujo
    GdipFillPath(graphics: *mut GpGraphics, brush: *mut GpBrush, path: *mut GpPath) -> GpStatus;
    GdipDrawPath(graphics: *mut GpGraphics, pen: *mut GpPen, path: *mut GpPath) -> GpStatus;
    GdipFillEllipse(graphics: *mut GpGraphics, brush: *mut GpBrush, x: f32, y: f32, width: f32, height: f32) -> GpStatus;

    // Tipografías
    GdipCreateFontFamilyFromName(name: *const u16, fontCollection: *mut c_void, fontFamily: *mut *mut GpFontFamily) -> GpStatus;
    GdipDeleteFontFamily(fontFamily: *mut GpFontFamily) -> GpStatus;
    GdipCreateFont(fontFamily: *mut GpFontFamily, emSize: f32, style: i32, unit: i32, font: *mut *mut GpFont) -> GpStatus;
    GdipDeleteFont(font: *mut GpFont) -> GpStatus;

    // Texto
    GdipCreateStringFormat(formatAttributes: i32, language: u16, format: *mut *mut GpStringFormat) -> GpStatus;
    GdipDeleteStringFormat(format: *mut GpStringFormat) -> GpStatus;
    GdipSetStringFormatAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    GdipSetStringFormatLineAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    GdipSetStringFormatFlags(format: *mut GpStringFormat, flags: i32) -> GpStatus;
    GdipDrawString(graphics: *mut GpGraphics, string: *const u16, length: i32, font: *mut GpFont, layoutRect: *const RectF, stringFormat: *mut GpStringFormat, brush: *mut GpBrush) -> GpStatus;
    GdipMeasureString(graphics: *mut GpGraphics, string: *const u16, length: i32, font: *mut GpFont, layoutRect: *const RectF, stringFormat: *mut GpStringFormat, boundingBox: *mut RectF, codepointsFitted: *mut i32, linesFilled: *mut i32) -> GpStatus;
});
