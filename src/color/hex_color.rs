use crate::error::HexError;
use crate::hex::Hex;

/// 8-bit RGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    /// Creates an opaque RGB color (`a = 255`).
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Creates an RGBA color.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Returns normalized channels in `[0.0, 1.0]`.
    pub fn to_f64_tuple(self) -> (f64, f64, f64, f64) {
        (
            self.r as f64 / 255.0,
            self.g as f64 / 255.0,
            self.b as f64 / 255.0,
            self.a as f64 / 255.0,
        )
    }
}

/// Output and explicit input hex color representations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HexColorFormat {
    /// `#RGB` (quantized to 4-bit nibbles on format).
    HashRgb,
    /// `#RGBA` (quantized to 4-bit nibbles on format).
    HashRgba,
    /// `#RRGGBB`
    HashRrggbb,
    /// `#RRGGBBAA`
    HashRrggbbaa,
    /// `0xRRGGBB`
    Hex0xRrggbb,
    /// `0xAARRGGBB` (Android / Flutter ARGB).
    Hex0xAarrggbb,
    /// `0xAABBGGRR` (ABGR).
    Hex0xAabbggrr,
}

/// Parses standard CSS hex colors (`#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `0xRRGGBB`, or bare 3/4/6/8 digits).
pub fn parse_hex_color(input: &str) -> Result<RgbaColor, HexError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let raw = s
        .strip_prefix('#')
        .or_else(|| s.strip_prefix("0x"))
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);

    parse_rgba_digits(raw)
}

/// Parses a hex color using an explicit channel ordering format (e.g. `0xAARRGGBB` or `0xAABBGGRR`).
pub fn parse_hex_color_as(input: &str, format: HexColorFormat) -> Result<RgbaColor, HexError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let raw = s
        .strip_prefix('#')
        .or_else(|| s.strip_prefix("0x"))
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);

    match format {
        HexColorFormat::HashRgb | HexColorFormat::HashRgba | HexColorFormat::HashRrggbb | HexColorFormat::HashRrggbbaa | HexColorFormat::Hex0xRrggbb => {
            parse_rgba_digits(raw)
        }
        HexColorFormat::Hex0xAarrggbb => {
            let [a, r, g, b] = parse_exact_4_bytes(raw, "ARGB hex color")?;
            Ok(RgbaColor { r, g, b, a })
        }
        HexColorFormat::Hex0xAabbggrr => {
            let [a, b, g, r] = parse_exact_4_bytes(raw, "ABGR hex color")?;
            Ok(RgbaColor { r, g, b, a })
        }
    }
}

/// Formats an `RgbaColor` into the requested hex color string.
pub fn format_hex_color(color: RgbaColor, format: HexColorFormat) -> String {
    match format {
        HexColorFormat::HashRgb => {
            format!("#{:x}{:x}{:x}", color.r >> 4, color.g >> 4, color.b >> 4)
        }
        HexColorFormat::HashRgba => format!(
            "#{:x}{:x}{:x}{:x}",
            color.r >> 4,
            color.g >> 4,
            color.b >> 4,
            color.a >> 4
        ),
        HexColorFormat::HashRrggbb => format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b),
        HexColorFormat::HashRrggbbaa => {
            format!("#{:02x}{:02x}{:02x}{:02x}", color.r, color.g, color.b, color.a)
        }
        HexColorFormat::Hex0xRrggbb => format!("0x{:02x}{:02x}{:02x}", color.r, color.g, color.b),
        HexColorFormat::Hex0xAarrggbb => {
            format!("0x{:02x}{:02x}{:02x}{:02x}", color.a, color.r, color.g, color.b)
        }
        HexColorFormat::Hex0xAabbggrr => {
            format!("0x{:02x}{:02x}{:02x}{:02x}", color.a, color.b, color.g, color.r)
        }
    }
}

fn parse_rgba_digits(raw: &str) -> Result<RgbaColor, HexError> {
    let bytes = raw.as_bytes();
    match bytes.len() {
        3 => {
            let r = parse_nibble(bytes[0], 0)?;
            let g = parse_nibble(bytes[1], 1)?;
            let b = parse_nibble(bytes[2], 2)?;
            Ok(RgbaColor::rgb(r * 17, g * 17, b * 17))
        }
        4 => {
            let r = parse_nibble(bytes[0], 0)?;
            let g = parse_nibble(bytes[1], 1)?;
            let b = parse_nibble(bytes[2], 2)?;
            let a = parse_nibble(bytes[3], 3)?;
            Ok(RgbaColor::rgba(r * 17, g * 17, b * 17, a * 17))
        }
        6 => {
            let r = parse_byte_pair(bytes[0], bytes[1], 0)?;
            let g = parse_byte_pair(bytes[2], bytes[3], 2)?;
            let b = parse_byte_pair(bytes[4], bytes[5], 4)?;
            Ok(RgbaColor::rgb(r, g, b))
        }
        8 => {
            let [r, g, b, a] = parse_exact_4_bytes(raw, "RGBA hex color")?;
            Ok(RgbaColor::rgba(r, g, b, a))
        }
        _ => Err(HexError::InvalidFormat {
            context: "hex color",
            detail: format!("expected 3, 4, 6, or 8 hex digits, got {}", bytes.len()),
        }),
    }
}

fn parse_exact_4_bytes(raw: &str, context: &'static str) -> Result<[u8; 4], HexError> {
    let bytes = raw.as_bytes();
    if bytes.len() != 8 {
        return Err(HexError::InvalidFormat {
            context,
            detail: format!("expected 8 hex digits, got {}", bytes.len()),
        });
    }
    Ok([
        parse_byte_pair(bytes[0], bytes[1], 0)?,
        parse_byte_pair(bytes[2], bytes[3], 2)?,
        parse_byte_pair(bytes[4], bytes[5], 4)?,
        parse_byte_pair(bytes[6], bytes[7], 6)?,
    ])
}

fn parse_nibble(b: u8, pos: usize) -> Result<u8, HexError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(HexError::InvalidHexChar {
            ch: b as char,
            position: pos,
        }),
    }
}

fn parse_byte_pair(hi: u8, lo: u8, pos: usize) -> Result<u8, HexError> {
    Ok((parse_nibble(hi, pos)? << 4) | parse_nibble(lo, pos + 1)?)
}

impl Hex {
    /// Parses the buffer as 3-byte RGB or 4-byte RGBA into an `RgbaColor`.
    pub fn to_rgba(&self) -> Result<RgbaColor, HexError> {
        match self.bytes.as_slice() {
            [r, g, b] => Ok(RgbaColor::rgb(*r, *g, *b)),
            [r, g, b, a] => Ok(RgbaColor::rgba(*r, *g, *b, *a)),
            _ => Err(HexError::InvalidLength {
                expected: "3 (RGB) or 4 (RGBA) bytes",
                actual: self.bytes.len(),
            }),
        }
    }

    /// Creates a 4-byte RGBA `Hex` buffer from an `RgbaColor`.
    pub fn from_rgba(color: RgbaColor) -> Self {
        Self::from_bytes(vec![color.r, color.g, color.b, color.a])
    }
}