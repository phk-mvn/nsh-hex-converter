use crate::bytes::codec::{HexCase, HexFormatOptions, OddNibbleMode, decode_flexible, encode_with};
use crate::error::HexError;
use crate::hex::Hex;

/// Target language or protocol literal format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralFormat {
    /// `{ 0xDE, 0xAD, 0xBE, 0xEF }`
    CArray,
    /// `&[0xDE, 0xAD, 0xBE, 0xEF]`
    RustSlice,
    /// `new Uint8Array([0xde, 0xad, 0xbe, 0xef])`
    JsUint8Array,
    /// `b"\xde\xad\xbe\xef"`
    PythonBytes,
    /// `"\xde\xad\xbe\xef"`
    EscapedString,
    /// `%DE%AD%BE%EF`
    UrlPercent,
}

/// Formats bytes into a source-code or protocol literal.
pub fn to_literal(bytes: &[u8], format: LiteralFormat) -> String {
    match format {
        LiteralFormat::CArray => {
            let inner = encode_with(
                bytes,
                &HexFormatOptions {
                    case: HexCase::Upper,
                    prefix: Some("0x".into()),
                    prefix_per_byte: true,
                    separator: ", ".into(),
                    ..Default::default()
                },
            );
            format!("{{ {inner} }}")
        }
        LiteralFormat::RustSlice => {
            let inner = encode_with(
                bytes,
                &HexFormatOptions {
                    case: HexCase::Upper,
                    prefix: Some("0x".into()),
                    prefix_per_byte: true,
                    separator: ", ".into(),
                    ..Default::default()
                },
            );
            format!("&[{inner}]")
        }
        LiteralFormat::JsUint8Array => {
            let inner = encode_with(
                bytes,
                &HexFormatOptions {
                    case: HexCase::Lower,
                    prefix: Some("0x".into()),
                    prefix_per_byte: true,
                    separator: ", ".into(),
                    ..Default::default()
                },
            );
            format!("new Uint8Array([{inner}])")
        }
        LiteralFormat::PythonBytes => {
            let inner = encode_with(
                bytes,
                &HexFormatOptions {
                    case: HexCase::Lower,
                    prefix: Some("\\x".into()),
                    prefix_per_byte: true,
                    ..Default::default()
                },
            );
            format!("b\"{inner}\"")
        }
        LiteralFormat::EscapedString => {
            let inner = encode_with(
                bytes,
                &HexFormatOptions {
                    case: HexCase::Lower,
                    prefix: Some("\\x".into()),
                    prefix_per_byte: true,
                    ..Default::default()
                },
            );
            format!("\"{inner}\"")
        }
        LiteralFormat::UrlPercent => encode_with(
            bytes,
            &HexFormatOptions {
                case: HexCase::Upper,
                prefix: Some("%".into()),
                prefix_per_byte: true,
                ..Default::default()
            },
        ),
    }
}

/// Parses bytes from C, Rust, JS, Python, escaped, or URL-percent literals.
pub fn from_literal(input: &str) -> Result<Vec<u8>, HexError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    if let Some(rest) = trimmed
        .strip_prefix("new Uint8Array(")
        .and_then(|s| s.strip_suffix(')'))
    {
        return decode_flexible(rest, OddNibbleMode::Reject);
    }

    if let Some(rest) = trimmed.strip_prefix('&') {
        return decode_flexible(rest, OddNibbleMode::Reject);
    }

    let unquoted = trimmed
        .strip_prefix("b\"")
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix("b'").and_then(|s| s.strip_suffix('\'')))
        .or_else(|| trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
        .or_else(|| trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));

    if let Some(body) = unquoted {
        return parse_escaped_body(body);
    }

    decode_flexible(trimmed, OddNibbleMode::Reject)
}

fn parse_escaped_body(body: &str) -> Result<Vec<u8>, HexError> {
    let bytes = body.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'x' | b'X' if i + 3 < bytes.len() => {
                    let pair = std::str::from_utf8(&bytes[i + 2..i + 4]).map_err(|_| {
                        HexError::InvalidFormat {
                            context: "escaped literal",
                            detail: "non-UTF8 hex escape".to_owned(),
                        }
                    })?;
                    let b = u8::from_str_radix(pair, 16).map_err(|_| HexError::InvalidFormat {
                        context: "escaped literal",
                        detail: format!("invalid \\x{pair} escape"),
                    })?;
                    out.push(b);
                    i += 4;
                    continue;
                }
                b'n' => {
                    out.push(b'\n');
                    i += 2;
                    continue;
                }
                b'r' => {
                    out.push(b'\r');
                    i += 2;
                    continue;
                }
                b't' => {
                    out.push(b'\t');
                    i += 2;
                    continue;
                }
                b'0' => {
                    out.push(0);
                    i += 2;
                    continue;
                }
                b'\\' | b'"' | b'\'' => {
                    out.push(bytes[i + 1]);
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        out.push(bytes[i]);
        i += 1;
    }

    Ok(out)
}

impl Hex {
    /// Formats bytes as a language or protocol literal.
    pub fn to_literal(&self, format: LiteralFormat) -> String {
        to_literal(&self.bytes, format)
    }

    /// Parses a language or protocol literal into a `Hex` buffer.
    pub fn from_literal(input: &str) -> Result<Self, HexError> {
        from_literal(input).map(Self::from_bytes)
    }
}