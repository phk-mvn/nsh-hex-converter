use nsh_core::prelude::*;

use crate::color::{
    HexColorFormat, blend_colors, bytes_to_rgb555, bytes_to_rgb565, cmyk_to_rgb, contrast_ratio,
    format_hex_color, hsl_to_rgb, hsv_to_rgb, invert_color, parse_hex_color, parse_hex_color_as,
    relative_luminance, rgb_to_cmyk, rgb_to_hsl, rgb_to_hsv, rgb555_to_bytes, rgb565_to_bytes,
};
use crate::nsh::types::{
    JsCmykColor, JsEndian, JsHexColorFormat, JsHslColor, JsHsvColor, JsRgbaColor,
};

/// Hex color parsing, color-space conversion, and WCAG utilities.
#[module]
pub struct Color;

#[module]
impl Color {
    /// Parses `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, or `0xRRGGBB` into RGBA.
    pub fn parse(input: String) -> Result<JsRgbaColor, String> {
        parse_hex_color(&input)
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Parses a hex color using explicit channel order (e.g. `0xAARRGGBB`, `0xAABBGGRR`).
    pub fn parse_as(input: String, format: JsHexColorFormat) -> Result<JsRgbaColor, String> {
        parse_hex_color_as(&input, format.into())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Formats an RGBA color into the requested hex format.
    pub fn format(color: JsRgbaColor, format: Option<JsHexColorFormat>) -> String {
        format_hex_color(
            color.into(),
            format.map(Into::into).unwrap_or(HexColorFormat::HashRrggbb),
        )
    }

    /// Converts RGBA to HSL.
    pub fn to_hsl(color: JsRgbaColor) -> JsHslColor {
        rgb_to_hsl(color.into()).into()
    }

    /// Converts HSL to RGBA.
    pub fn from_hsl(hsl: JsHslColor) -> JsRgbaColor {
        hsl_to_rgb(hsl.into()).into()
    }

    /// Converts RGBA to HSV.
    pub fn to_hsv(color: JsRgbaColor) -> JsHsvColor {
        rgb_to_hsv(color.into()).into()
    }

    /// Converts HSV to RGBA.
    pub fn from_hsv(hsv: JsHsvColor) -> JsRgbaColor {
        hsv_to_rgb(hsv.into()).into()
    }

    /// Converts RGBA to CMYK.
    pub fn to_cmyk(color: JsRgbaColor) -> JsCmykColor {
        rgb_to_cmyk(color.into()).into()
    }

    /// Converts CMYK to RGBA.
    pub fn from_cmyk(cmyk: JsCmykColor) -> JsRgbaColor {
        cmyk_to_rgb(cmyk.into()).into()
    }

    /// Encodes RGBA into 2-byte RGB565.
    pub fn to_rgb565(color: JsRgbaColor, endian: Option<JsEndian>) -> Vec<u8> {
        rgb565_to_bytes(color.into(), endian.map(Into::into).unwrap_or_default()).to_vec()
    }

    /// Decodes 2-byte RGB565 into RGBA.
    pub fn from_rgb565(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<JsRgbaColor, String> {
        bytes_to_rgb565(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Encodes RGBA into 2-byte RGB555.
    pub fn to_rgb555(color: JsRgbaColor, endian: Option<JsEndian>) -> Vec<u8> {
        rgb555_to_bytes(color.into(), endian.map(Into::into).unwrap_or_default()).to_vec()
    }

    /// Decodes 2-byte RGB555 into RGBA.
    pub fn from_rgb555(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<JsRgbaColor, String> {
        bytes_to_rgb555(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Computes WCAG 2.1 relative luminance (`0.0..=1.0`).
    pub fn luminance(color: JsRgbaColor) -> f64 {
        relative_luminance(color.into())
    }

    /// Computes WCAG 2.1 contrast ratio (`1.0..=21.0`).
    pub fn contrast_ratio(a: JsRgbaColor, b: JsRgbaColor) -> f64 {
        contrast_ratio(a.into(), b.into())
    }

    /// Inverts RGB channels while preserving alpha.
    pub fn invert(color: JsRgbaColor) -> JsRgbaColor {
        invert_color(color.into()).into()
    }

    /// Linearly blends two colors by `t` in `[0.0, 1.0]`.
    pub fn blend(a: JsRgbaColor, b: JsRgbaColor, t: f64) -> JsRgbaColor {
        blend_colors(a.into(), b.into(), t).into()
    }
}