use nsh_core::prelude::*;

use crate::bytes::{
    OddNibbleMode, decode_flexible, decode_strict, encode, encode_upper, encode_with,
    from_literal, is_valid_hex, normalize_hex, swap_endian, to_literal,
};
use crate::nsh::types::{JsHexFormatOptions, JsLiteralFormat, JsOddNibbleMode};

/// Raw byte and HEX formatting helpers.
#[module]
pub struct Bytes;

#[module]
impl Bytes {
    /// Encodes bytes into a lowercase hex string.
    pub fn encode(bytes: Vec<u8>) -> String {
        encode(&bytes)
    }

    /// Encodes bytes into an uppercase hex string.
    pub fn encode_upper(bytes: Vec<u8>) -> String {
        encode_upper(&bytes)
    }

    /// Encodes bytes with custom formatting options.
    pub fn encode_with(bytes: Vec<u8>, options: JsHexFormatOptions) -> String {
        encode_with(&bytes, &options.into())
    }

    /// Decodes a flexible hex string (ignoring delimiters and `0x`/`\x`/`U+`/`%`/`#`).
    pub fn decode(input: String, odd_mode: Option<JsOddNibbleMode>) -> Result<Vec<u8>, String> {
        decode_flexible(&input, odd_mode.map(Into::into).unwrap_or_default())
            .map_err(|e| e.to_string())
    }

    /// Decodes a strict hex string (optional single `0x`/`#` prefix, even nibble count).
    pub fn decode_strict(input: String) -> Result<Vec<u8>, String> {
        decode_strict(&input).map_err(|e| e.to_string())
    }

    /// Checks whether `input` is valid hex (`strict` defaults to `false`).
    pub fn is_valid(input: String, strict: Option<bool>) -> bool {
        is_valid_hex(&input, strict.unwrap_or(false))
    }

    /// Parses flexible hex input and reformats it with `options`.
    pub fn normalize(
        input: String,
        options: Option<JsHexFormatOptions>,
        odd_mode: Option<JsOddNibbleMode>,
    ) -> Result<String, String> {
        normalize_hex(
            &input,
            odd_mode.map(Into::into).unwrap_or_default(),
            &options.map(Into::into).unwrap_or_default(),
        )
        .map_err(|e| e.to_string())
    }

    /// Reverses byte order globally or per `word_bytes` chunk.
    pub fn swap_endian(bytes: Vec<u8>, word_bytes: Option<u32>) -> Result<Vec<u8>, String> {
        swap_endian(&bytes, word_bytes.map(|w| w as usize)).map_err(|e| e.to_string())
    }

    /// Decodes flexible hex directly (`OddNibbleMode::Reject`).
    pub fn parse_hex(input: String) -> Result<Vec<u8>, String> {
        decode_flexible(&input, OddNibbleMode::Reject).map_err(|e| e.to_string())
    }
}

/// Source-code and protocol byte literal conversions.
#[module]
pub struct Literal;

#[module]
impl Literal {
    /// Formats bytes as a C, Rust, JS, Python, escaped, or URL-percent literal.
    pub fn format(bytes: Vec<u8>, style: JsLiteralFormat) -> String {
        to_literal(&bytes, style.into())
    }

    /// Parses bytes from C, Rust, JS, Python, escaped, or URL-percent literals.
    pub fn parse(input: String) -> Result<Vec<u8>, String> {
        from_literal(&input).map_err(|e| e.to_string())
    }
}