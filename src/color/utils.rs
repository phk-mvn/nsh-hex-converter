use crate::color::hex_color::RgbaColor;

/// Computes WCAG 2.1 relative luminance in `[0.0, 1.0]`.
pub fn relative_luminance(color: RgbaColor) -> f64 {
    fn linearize(c: u8) -> f64 {
        let s = c as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }

    0.2126 * linearize(color.r) + 0.7152 * linearize(color.g) + 0.0722 * linearize(color.b)
}

/// Computes the WCAG 2.1 contrast ratio between two colors (`1.0` to `21.0`).
pub fn contrast_ratio(a: RgbaColor, b: RgbaColor) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Inverts RGB channels while preserving alpha.
pub fn invert_color(color: RgbaColor) -> RgbaColor {
    RgbaColor {
        r: 255 - color.r,
        g: 255 - color.g,
        b: 255 - color.b,
        a: color.a,
    }
}

/// Linearly blends two colors by `t` clamped to `[0.0, 1.0]`.
pub fn blend_colors(a: RgbaColor, b: RgbaColor, t: f64) -> RgbaColor {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f64 + (y as f64 - x as f64) * t).round() as u8 };
    RgbaColor {
        r: lerp(a.r, b.r),
        g: lerp(a.g, b.g),
        b: lerp(a.b, b.b),
        a: lerp(a.a, b.a),
    }
}