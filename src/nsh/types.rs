use nsh_core::prelude::*;

use crate::bytes::{Endian, HexCase, HexFormatOptions, LiteralFormat, OddNibbleMode};

/// Letter case for formatted hexadecimal output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum JsHexCase {
    /// Lowercase `a-f`.
    Lower,
    /// Uppercase `A-F`.
    Upper,
}

impl From<JsHexCase> for HexCase {
    fn from(v: JsHexCase) -> Self {
        match v {
            JsHexCase::Lower => Self::Lower,
            JsHexCase::Upper => Self::Upper,
        }
    }
}

/// Strategy when hexadecimal input has an odd number of nibbles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum JsOddNibbleMode {
    /// Reject odd-length input.
    Reject,
    /// Pad leading zero nibble.
    PadLeft,
    /// Pad trailing zero nibble.
    PadRight,
}

impl From<JsOddNibbleMode> for OddNibbleMode {
    fn from(v: JsOddNibbleMode) -> Self {
        match v {
            JsOddNibbleMode::Reject => Self::Reject,
            JsOddNibbleMode::PadLeft => Self::PadLeft,
            JsOddNibbleMode::PadRight => Self::PadRight,
        }
    }
}

/// Byte order for numeric and word-level conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum JsEndian {
    /// Big-endian (network order).
    Big,
    /// Little-endian.
    Little,
}

impl From<JsEndian> for Endian {
    fn from(v: JsEndian) -> Self {
        match v {
            JsEndian::Big => Self::Big,
            JsEndian::Little => Self::Little,
        }
    }
}

/// Formatting options for converting bytes to a hex string.
#[derive(Debug, Clone, Default, JsObject)]
pub struct JsHexFormatOptions {
    /// Output letter case (`"lower"` or `"upper"`).
    pub case: Option<JsHexCase>,
    /// Optional prefix (e.g. `"0x"`, `"\\x"`, `"%"`).
    pub prefix: Option<String>,
    /// When `true`, emit `prefix` before every byte.
    pub prefix_per_byte: Option<bool>,
    /// Separator inserted between groups of bytes.
    pub separator: Option<String>,
    /// Bytes per group before inserting `separator`.
    pub group_size: Option<u32>,
    /// Minimum byte width after zero-padding.
    pub pad_to_bytes: Option<u32>,
    /// Pad on the left (`true`) or right (`false`).
    pub pad_left: Option<bool>,
}

impl From<JsHexFormatOptions> for HexFormatOptions {
    fn from(v: JsHexFormatOptions) -> Self {
        Self {
            case: v.case.map(Into::into).unwrap_or_default(),
            prefix: v.prefix,
            prefix_per_byte: v.prefix_per_byte.unwrap_or(false),
            separator: v.separator.unwrap_or_default(),
            group_size: v.group_size.unwrap_or(1) as usize,
            pad_to_bytes: v.pad_to_bytes.map(|n| n as usize),
            pad_left: v.pad_left.unwrap_or(true),
        }
    }
}

/// Code or protocol literal style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum JsLiteralFormat {
    /// `{ 0xDE, 0xAD }`
    CArray,
    /// `&[0xDE, 0xAD]`
    RustSlice,
    /// `new Uint8Array([0xde, 0xad])`
    JsUint8Array,
    /// `b"\xde\xad"`
    PythonBytes,
    /// `"\xde\xad"`
    EscapedString,
    /// `%DE%AD`
    UrlPercent,
}

impl From<JsLiteralFormat> for LiteralFormat {
    fn from(v: JsLiteralFormat) -> Self {
        match v {
            JsLiteralFormat::CArray => Self::CArray,
            JsLiteralFormat::RustSlice => Self::RustSlice,
            JsLiteralFormat::JsUint8Array => Self::JsUint8Array,
            JsLiteralFormat::PythonBytes => Self::PythonBytes,
            JsLiteralFormat::EscapedString => Self::EscapedString,
            JsLiteralFormat::UrlPercent => Self::UrlPercent,
        }
    }
}

#[cfg(feature = "numbers")]
mod numbers_types {
    use nsh_core::prelude::*;

    use crate::numbers::{FloatClass, FloatInfo};

    /// Classification of an IEEE-754 floating-point value.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
    pub enum JsFloatClass {
        Zero,
        Subnormal,
        Normal,
        Infinity,
        Nan,
    }

    /// Decomposed IEEE-754 floating-point components.
    #[derive(Debug, Clone, JsObject)]
    pub struct JsFloatInfo {
        /// Sign bit (`true` when negative).
        pub sign: bool,
        /// Raw biased exponent.
        pub biased_exponent: u32,
        /// Unbiased signed exponent.
        pub unbiased_exponent: i32,
        /// Lowercase hex mantissa bits.
        pub mantissa_hex: String,
        /// IEEE-754 value class.
        pub class: JsFloatClass,
        /// Decoded numeric value.
        pub value: f64,
    }

    impl From<FloatInfo> for JsFloatInfo {
        fn from(v: FloatInfo) -> Self {
            Self {
                sign: v.sign,
                biased_exponent: v.biased_exponent,
                unbiased_exponent: v.unbiased_exponent,
                mantissa_hex: v.mantissa_hex,
                class: match v.class {
                    FloatClass::Zero => JsFloatClass::Zero,
                    FloatClass::Subnormal => JsFloatClass::Subnormal,
                    FloatClass::Normal => JsFloatClass::Normal,
                    FloatClass::Infinity => JsFloatClass::Infinity,
                    FloatClass::NaN => JsFloatClass::Nan,
                },
                value: v.value_f64,
            }
        }
    }

    /// Decoded ULEB128 varint result.
    #[derive(Debug, Clone, JsObject)]
    pub struct JsUlebResult {
        /// Decoded unsigned integer as a decimal string.
        pub value: String,
        /// Number of input bytes consumed.
        pub bytes_consumed: u32,
    }

    /// Decoded SLEB128 varint result.
    #[derive(Debug, Clone, JsObject)]
    pub struct JsSlebResult {
        /// Decoded signed integer as a decimal string.
        pub value: String,
        /// Number of input bytes consumed.
        pub bytes_consumed: u32,
    }
}

#[cfg(feature = "numbers")]
pub use numbers_types::*;

#[cfg(feature = "color")]
mod color_types {
    use nsh_core::prelude::*;

    use crate::color::{CmykColor, HexColorFormat, HslColor, HsvColor, RgbaColor};

    /// 8-bit RGBA color.
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsRgbaColor {
        /// Red channel (`0..=255`).
        pub r: u16,
        /// Green channel (`0..=255`).
        pub g: u16,
        /// Blue channel (`0..=255`).
        pub b: u16,
        /// Alpha channel (`0..=255`).
        pub a: u16,
    }

    impl From<RgbaColor> for JsRgbaColor {
        fn from(c: RgbaColor) -> Self {
            Self {
                r: c.r as u16,
                g: c.g as u16,
                b: c.b as u16,
                a: c.a as u16,
            }
        }
    }

    impl From<JsRgbaColor> for RgbaColor {
        fn from(c: JsRgbaColor) -> Self {
            Self {
                r: c.r.min(255) as u8,
                g: c.g.min(255) as u8,
                b: c.b.min(255) as u8,
                a: c.a.min(255) as u8,
            }
        }
    }

    /// HSL color (`h` in `0..360`, `s` and `l` in `0..=100`, `a` in `0..=1`).
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsHslColor {
        /// Hue angle in degrees.
        pub h: f64,
        /// Saturation percentage.
        pub s: f64,
        /// Lightness percentage.
        pub l: f64,
        /// Alpha in `0..=1`.
        pub a: f64,
    }

    impl From<HslColor> for JsHslColor {
        fn from(c: HslColor) -> Self {
            Self { h: c.h, s: c.s, l: c.l, a: c.a }
        }
    }

    impl From<JsHslColor> for HslColor {
        fn from(c: JsHslColor) -> Self {
            Self { h: c.h, s: c.s, l: c.l, a: c.a }
        }
    }

    /// HSV color (`h` in `0..360`, `s` and `v` in `0..=100`, `a` in `0..=1`).
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsHsvColor {
        /// Hue angle in degrees.
        pub h: f64,
        /// Saturation percentage.
        pub s: f64,
        /// Value/brightness percentage.
        pub v: f64,
        /// Alpha in `0..=1`.
        pub a: f64,
    }

    impl From<HsvColor> for JsHsvColor {
        fn from(c: HsvColor) -> Self {
            Self { h: c.h, s: c.s, v: c.v, a: c.a }
        }
    }

    impl From<JsHsvColor> for HsvColor {
        fn from(c: JsHsvColor) -> Self {
            Self { h: c.h, s: c.s, v: c.v, a: c.a }
        }
    }

    /// CMYK color (`0..=100`).
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsCmykColor {
        /// Cyan percentage.
        pub c: f64,
        /// Magenta percentage.
        pub m: f64,
        /// Yellow percentage.
        pub y: f64,
        /// Key/black percentage.
        pub k: f64,
    }

    impl From<CmykColor> for JsCmykColor {
        fn from(c: CmykColor) -> Self {
            Self { c: c.c, m: c.m, y: c.y, k: c.k }
        }
    }

    impl From<JsCmykColor> for CmykColor {
        fn from(c: JsCmykColor) -> Self {
            Self { c: c.c, m: c.m, y: c.y, k: c.k }
        }
    }

    /// Hex color format representation.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
    pub enum JsHexColorFormat {
        /// `#RGB`
        HashRgb,
        /// `#RGBA`
        HashRgba,
        /// `#RRGGBB`
        HashRrggbb,
        /// `#RRGGBBAA`
        HashRrggbbaa,
        /// `0xRRGGBB`
        Hex0xRrggbb,
        /// `0xAARRGGBB`
        Hex0xAarrggbb,
        /// `0xAABBGGRR`
        Hex0xAabbggrr,
    }

    impl From<JsHexColorFormat> for HexColorFormat {
        fn from(v: JsHexColorFormat) -> Self {
            match v {
                JsHexColorFormat::HashRgb => Self::HashRgb,
                JsHexColorFormat::HashRgba => Self::HashRgba,
                JsHexColorFormat::HashRrggbb => Self::HashRrggbb,
                JsHexColorFormat::HashRrggbbaa => Self::HashRrggbbaa,
                JsHexColorFormat::Hex0xRrggbb => Self::Hex0xRrggbb,
                JsHexColorFormat::Hex0xAarrggbb => Self::Hex0xAarrggbb,
                JsHexColorFormat::Hex0xAabbggrr => Self::Hex0xAabbggrr,
            }
        }
    }
}

#[cfg(feature = "color")]
pub use color_types::*;

#[cfg(feature = "net")]
mod net_types {
    use nsh_core::prelude::*;

    use crate::net::{MacFormat, TimestampUnit, UuidInfo, UuidVariant};

    /// UUID variant classification.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
    pub enum JsUuidVariant {
        Ncs,
        Rfc4122,
        Microsoft,
        Future,
    }

    /// UUID metadata.
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsUuidInfo {
        /// UUID version nibble (`1..=8`).
        pub version: u16,
        /// UUID variant.
        pub variant: JsUuidVariant,
    }

    impl From<UuidInfo> for JsUuidInfo {
        fn from(v: UuidInfo) -> Self {
            Self {
                version: v.version as u16,
                variant: match v.variant {
                    UuidVariant::Ncs => JsUuidVariant::Ncs,
                    UuidVariant::Rfc4122 => JsUuidVariant::Rfc4122,
                    UuidVariant::Microsoft => JsUuidVariant::Microsoft,
                    UuidVariant::Future => JsUuidVariant::Future,
                },
            }
        }
    }

    /// MAC-48 formatting style.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
    pub enum JsMacFormat {
        ColonLower,
        ColonUpper,
        DashLower,
        DashUpper,
        CiscoDotLower,
        CiscoDotUpper,
        CompactLower,
        CompactUpper,
    }

    impl From<JsMacFormat> for MacFormat {
        fn from(v: JsMacFormat) -> Self {
            match v {
                JsMacFormat::ColonLower => Self::ColonLower,
                JsMacFormat::ColonUpper => Self::ColonUpper,
                JsMacFormat::DashLower => Self::DashLower,
                JsMacFormat::DashUpper => Self::DashUpper,
                JsMacFormat::CiscoDotLower => Self::CiscoDotLower,
                JsMacFormat::CiscoDotUpper => Self::CiscoDotUpper,
                JsMacFormat::CompactLower => Self::CompactLower,
                JsMacFormat::CompactUpper => Self::CompactUpper,
            }
        }
    }

    /// Unix timestamp unit.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
    pub enum JsTimestampUnit {
        Seconds,
        Milliseconds,
        Microseconds,
        Nanoseconds,
    }

    impl From<JsTimestampUnit> for TimestampUnit {
        fn from(v: JsTimestampUnit) -> Self {
            match v {
                JsTimestampUnit::Seconds => Self::Seconds,
                JsTimestampUnit::Milliseconds => Self::Milliseconds,
                JsTimestampUnit::Microseconds => Self::Microseconds,
                JsTimestampUnit::Nanoseconds => Self::Nanoseconds,
            }
        }
    }
}

#[cfg(feature = "net")]
pub use net_types::*;

#[cfg(feature = "dump")]
mod dump_types {
    use nsh_core::prelude::*;

    use crate::dump::{ByteDiff, HexDumpLine, HexDumpOptions};

    /// Options controlling canonical hexdump formatting.
    #[derive(Debug, Clone, Default, JsObject)]
    pub struct JsHexDumpOptions {
        /// Bytes rendered per line (default `16`).
        pub bytes_per_line: Option<u32>,
        /// Starting offset address (default `0`).
        pub base_offset: Option<u32>,
        /// Render uppercase hex digits.
        pub uppercase: Option<bool>,
        /// Visual column split every `N` bytes (default `8`, `0` disables).
        pub group_size: Option<u32>,
        /// Include ASCII sidebar (default `true`).
        pub show_ascii: Option<bool>,
        /// Replacement single-character string for non-printable bytes (default `"."`).
        pub non_printable: Option<String>,
    }

    impl From<JsHexDumpOptions> for HexDumpOptions {
        fn from(v: JsHexDumpOptions) -> Self {
            let non_printable = v
                .non_printable
                .and_then(|s| s.chars().next())
                .unwrap_or('.');
            Self {
                bytes_per_line: v.bytes_per_line.unwrap_or(16) as usize,
                base_offset: v.base_offset.unwrap_or(0) as u64,
                uppercase: v.uppercase.unwrap_or(false),
                group_size: v.group_size.unwrap_or(8) as usize,
                show_ascii: v.show_ascii.unwrap_or(true),
                non_printable,
            }
        }
    }

    /// Single structured line of a hexdump.
    #[derive(Debug, Clone, JsObject)]
    pub struct JsHexDumpLine {
        /// Numeric offset of the line.
        pub offset: u32,
        /// Zero-padded hex offset string.
        pub offset_hex: String,
        /// Formatted individual hex byte strings.
        pub hex_bytes: Vec<String>,
        /// Aligned hex column string.
        pub hex_column: String,
        /// Printable ASCII sidebar.
        pub ascii: String,
    }

    impl From<HexDumpLine> for JsHexDumpLine {
        fn from(v: HexDumpLine) -> Self {
            Self {
                offset: v.offset as u32,
                offset_hex: v.offset_hex,
                hex_bytes: v.hex_bytes,
                hex_column: v.hex_column,
                ascii: v.ascii,
            }
        }
    }

    /// Single byte difference between two buffers.
    #[derive(Debug, Clone, Copy, JsObject)]
    pub struct JsByteDiff {
        /// Zero-based byte offset.
        pub offset: u32,
        /// Left byte value, if present.
        pub left: Option<u16>,
        /// Right byte value, if present.
        pub right: Option<u16>,
    }

    impl From<ByteDiff> for JsByteDiff {
        fn from(v: ByteDiff) -> Self {
            Self {
                offset: v.offset as u32,
                left: v.left.map(|b| b as u16),
                right: v.right.map(|b| b as u16),
            }
        }
    }
}

#[cfg(feature = "dump")]
pub use dump_types::*;

#[cfg(feature = "inspect")]
mod inspect_types {
    use nsh_core::prelude::*;

    use crate::inspect::HexInspection;

    /// Inspection summary and format hints for a byte buffer.
    #[derive(Debug, Clone, JsObject)]
    pub struct JsHexInspection {
        /// Total byte count.
        pub byte_length: u32,
        /// Total bit count.
        pub bit_length: u32,
        /// Count of `0x00` bytes.
        pub zero_bytes: u32,
        /// Count of printable ASCII bytes.
        pub printable_ascii_bytes: u32,
        /// Shannon entropy in bits per byte (`0.0..=8.0`).
        pub shannon_entropy: f64,
        /// Whether the bytes form valid non-empty UTF-8.
        pub is_valid_utf8: bool,
        /// Whether all bytes are valid ASCII (`<= 0x7F`).
        pub is_valid_ascii: bool,
        /// Plausible data interpretations.
        pub possible_formats: Vec<String>,
    }

    impl From<HexInspection> for JsHexInspection {
        fn from(v: HexInspection) -> Self {
            Self {
                byte_length: v.byte_length as u32,
                bit_length: v.bit_length as u32,
                zero_bytes: v.zero_bytes as u32,
                printable_ascii_bytes: v.printable_ascii_bytes as u32,
                shannon_entropy: v.shannon_entropy,
                is_valid_utf8: v.is_valid_utf8,
                is_valid_ascii: v.is_valid_ascii,
                possible_formats: v.possible_formats,
            }
        }
    }
}

#[cfg(feature = "inspect")]
pub use inspect_types::*;