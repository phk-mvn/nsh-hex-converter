use crate::bytes::Endian;
use crate::color::hex_color::RgbaColor;
use crate::error::HexError;

/// HSL color (`h` in `0..360`, `s` and `l` in `0..=100`, `a` in `0..=1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HslColor {
    pub h: f64,
    pub s: f64,
    pub l: f64,
    pub a: f64,
}

/// HSV/HSB color (`h` in `0..360`, `s` and `v` in `0..=100`, `a` in `0..=1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsvColor {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}

/// CMYK color (`c`, `m`, `y`, `k` in `0..=100`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CmykColor {
    pub c: f64,
    pub m: f64,
    pub y: f64,
    pub k: f64,
}

/// Converts `RgbaColor` to `HslColor`.
pub fn rgb_to_hsl(color: RgbaColor) -> HslColor {
    let (r, g, b, a) = color.to_f64_tuple();
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) / 2.0;

    let (h, s) = if delta == 0.0 {
        (0.0, 0.0)
    } else {
        let s = delta / (1.0 - (2.0 * l - 1.0).abs());
        let h = hue_deg(r, g, b, max, delta);
        (h, s)
    };

    HslColor {
        h,
        s: s * 100.0,
        l: l * 100.0,
        a,
    }
}

/// Converts `HslColor` back to `RgbaColor`.
pub fn hsl_to_rgb(hsl: HslColor) -> RgbaColor {
    let h = hsl.h.rem_euclid(360.0);
    let s = (hsl.s / 100.0).clamp(0.0, 1.0);
    let l = (hsl.l / 100.0).clamp(0.0, 1.0);
    let a = hsl.a.clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r1, g1, b1) = sector_rgb(h, c, x);
    RgbaColor::rgba(
        to_u8_channel(r1 + m),
        to_u8_channel(g1 + m),
        to_u8_channel(b1 + m),
        to_u8_channel(a),
    )
}

/// Converts `RgbaColor` to `HsvColor`.
pub fn rgb_to_hsv(color: RgbaColor) -> HsvColor {
    let (r, g, b, a) = color.to_f64_tuple();
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else {
        hue_deg(r, g, b, max, delta)
    };
    let s = if max == 0.0 { 0.0 } else { delta / max };

    HsvColor {
        h,
        s: s * 100.0,
        v: max * 100.0,
        a,
    }
}

/// Converts `HsvColor` back to `RgbaColor`.
pub fn hsv_to_rgb(hsv: HsvColor) -> RgbaColor {
    let h = hsv.h.rem_euclid(360.0);
    let s = (hsv.s / 100.0).clamp(0.0, 1.0);
    let v = (hsv.v / 100.0).clamp(0.0, 1.0);
    let a = hsv.a.clamp(0.0, 1.0);

    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = sector_rgb(h, c, x);
    RgbaColor::rgba(
        to_u8_channel(r1 + m),
        to_u8_channel(g1 + m),
        to_u8_channel(b1 + m),
        to_u8_channel(a),
    )
}

/// Converts `RgbaColor` (ignoring alpha) to `CmykColor`.
pub fn rgb_to_cmyk(color: RgbaColor) -> CmykColor {
    let (r, g, b, _) = color.to_f64_tuple();
    let k = 1.0 - r.max(g).max(b);
    if (1.0 - k) <= f64::EPSILON {
        return CmykColor {
            c: 0.0,
            m: 0.0,
            y: 0.0,
            k: 100.0,
        };
    }
    let denom = 1.0 - k;
    CmykColor {
        c: ((1.0 - r - k) / denom) * 100.0,
        m: ((1.0 - g - k) / denom) * 100.0,
        y: ((1.0 - b - k) / denom) * 100.0,
        k: k * 100.0,
    }
}

/// Converts `CmykColor` to an opaque `RgbaColor`.
pub fn cmyk_to_rgb(cmyk: CmykColor) -> RgbaColor {
    let c = (cmyk.c / 100.0).clamp(0.0, 1.0);
    let m = (cmyk.m / 100.0).clamp(0.0, 1.0);
    let y = (cmyk.y / 100.0).clamp(0.0, 1.0);
    let k = (cmyk.k / 100.0).clamp(0.0, 1.0);

    RgbaColor::rgb(
        to_u8_channel((1.0 - c) * (1.0 - k)),
        to_u8_channel((1.0 - m) * (1.0 - k)),
        to_u8_channel((1.0 - y) * (1.0 - k)),
    )
}

/// Packs an `RgbaColor` into 16-bit RGB565.
pub fn rgb_to_rgb565(color: RgbaColor) -> u16 {
    (((color.r as u16) & 0xf8) << 8)
        | (((color.g as u16) & 0xfc) << 3)
        | ((color.b as u16) >> 3)
}

/// Unpacks 16-bit RGB565 into an opaque `RgbaColor`.
pub fn rgb565_to_rgb(value: u16) -> RgbaColor {
    let r5 = ((value >> 11) & 0x1f) as u8;
    let g6 = ((value >> 5) & 0x3f) as u8;
    let b5 = (value & 0x1f) as u8;
    RgbaColor::rgb((r5 << 3) | (r5 >> 2), (g6 << 2) | (g6 >> 4), (b5 << 3) | (b5 >> 2))
}

/// Encodes `RgbaColor` as 2-byte RGB565 with the given byte order.
pub fn rgb565_to_bytes(color: RgbaColor, endian: Endian) -> [u8; 2] {
    let v = rgb_to_rgb565(color);
    match endian {
        Endian::Big => v.to_be_bytes(),
        Endian::Little => v.to_le_bytes(),
    }
}

/// Decodes 2-byte RGB565 into `RgbaColor`.
pub fn bytes_to_rgb565(bytes: &[u8], endian: Endian) -> Result<RgbaColor, HexError> {
    let arr: [u8; 2] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "2 bytes for RGB565",
        actual: bytes.len(),
    })?;
    let v = match endian {
        Endian::Big => u16::from_be_bytes(arr),
        Endian::Little => u16::from_le_bytes(arr),
    };
    Ok(rgb565_to_rgb(v))
}

/// Packs an `RgbaColor` into 15-bit RGB555.
pub fn rgb_to_rgb555(color: RgbaColor) -> u16 {
    (((color.r as u16) & 0xf8) << 7)
        | (((color.g as u16) & 0xf8) << 2)
        | ((color.b as u16) >> 3)
}

/// Unpacks 15-bit RGB555 into an opaque `RgbaColor`.
pub fn rgb555_to_rgb(value: u16) -> RgbaColor {
    let r5 = ((value >> 10) & 0x1f) as u8;
    let g5 = ((value >> 5) & 0x1f) as u8;
    let b5 = (value & 0x1f) as u8;
    RgbaColor::rgb((r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2))
}

/// Encodes `RgbaColor` as 2-byte RGB555 with the given byte order.
pub fn rgb555_to_bytes(color: RgbaColor, endian: Endian) -> [u8; 2] {
    let v = rgb_to_rgb555(color);
    match endian {
        Endian::Big => v.to_be_bytes(),
        Endian::Little => v.to_le_bytes(),
    }
}

/// Decodes 2-byte RGB555 into `RgbaColor`.
pub fn bytes_to_rgb555(bytes: &[u8], endian: Endian) -> Result<RgbaColor, HexError> {
    let arr: [u8; 2] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "2 bytes for RGB555",
        actual: bytes.len(),
    })?;
    let v = match endian {
        Endian::Big => u16::from_be_bytes(arr),
        Endian::Little => u16::from_le_bytes(arr),
    };
    Ok(rgb555_to_rgb(v))
}

fn hue_deg(r: f64, g: f64, b: f64, max: f64, delta: f64) -> f64 {
    let raw = if (max - r).abs() <= f64::EPSILON {
        60.0 * (((g - b) / delta) % 6.0)
    } else if (max - g).abs() <= f64::EPSILON {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    raw.rem_euclid(360.0)
}

fn sector_rgb(h: f64, c: f64, x: f64) -> (f64, f64, f64) {
    if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    }
}

#[inline]
fn to_u8_channel(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}