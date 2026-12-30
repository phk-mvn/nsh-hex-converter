use nsh_core::prelude::*;

#[cfg(feature = "bitwise")]
use crate::bitwise::xor_repeating;
#[cfg(feature = "bitwise")]
use crate::bytes::OddNibbleMode;
use crate::hex::Hex as CoreHex;
use crate::nsh::types::{JsHexFormatOptions, JsLiteralFormat, JsOddNibbleMode};
#[cfg(feature = "inspect")]
use crate::nsh::types::JsHexInspection;

/// Chainable HEX byte buffer.
#[class]
pub struct Hex {
    inner: CoreHex,
}

#[class]
impl Hex {
    /// Creates an empty `Hex` buffer.
    pub fn new() -> Self {
        Self { inner: CoreHex::default() }
    }

    /// Creates a `Hex` buffer from raw bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self {
            inner: CoreHex::from_bytes(bytes),
        }
    }

    /// Parses a flexible hex string into a `Hex` instance.
    pub fn parse(input: String, odd_mode: Option<JsOddNibbleMode>) -> Result<Self, String> {
        CoreHex::parse_with(&input, odd_mode.map(Into::into).unwrap_or_default())
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Creates a `Hex` instance from UTF-8 text.
    #[cfg(feature = "text")]
    pub fn from_utf8(text: String) -> Self {
        Self {
            inner: CoreHex::from_utf8(&text),
        }
    }

    /// Decodes Base64/Base64URL into a `Hex` instance.
    #[cfg(feature = "encodings")]
    pub fn from_base64(input: String) -> Result<Self, String> {
        CoreHex::from_base64(&input)
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Parses an unsigned decimal string into a big-endian `Hex` instance.
    #[cfg(feature = "numbers")]
    pub fn from_decimal(decimal: String) -> Result<Self, String> {
        CoreHex::from_decimal(&decimal)
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Parses a UUID string into a 16-byte `Hex` instance.
    #[cfg(feature = "net")]
    pub fn from_uuid(input: String) -> Result<Self, String> {
        CoreHex::from_uuid(&input)
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Parses a literal (C, Rust, JS, Python, escaped, URL-percent) into `Hex`.
    pub fn from_literal(input: String) -> Result<Self, String> {
        CoreHex::from_literal(&input)
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Parses a strict hex string (`OddNibbleMode::Reject`).
    pub fn parse_strict(input: String) -> Result<Self, String> {
        CoreHex::parse_strict(&input)
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Byte count of the buffer.
    #[getter]
    pub fn length(&self) -> u32 {
        self.inner.len() as u32
    }

    /// Returns the underlying bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.inner.as_bytes().to_vec()
    }

    /// Formats as compact lowercase hex.
    pub fn to_hex(&self) -> String {
        self.inner.to_hex()
    }

    /// Formats as compact uppercase hex.
    pub fn to_hex_upper(&self) -> String {
        self.inner.to_hex_upper()
    }

    /// Formats with custom options.
    pub fn format(&self, options: JsHexFormatOptions) -> String {
        self.inner.format(&options.into())
    }

    /// Formats as a language or protocol literal.
    pub fn to_literal(&self, style: JsLiteralFormat) -> String {
        self.inner.to_literal(style.into())
    }

    /// Reverses byte order globally or per `word_bytes` chunk.
    pub fn swap_endian(&self, word_bytes: Option<u32>) -> Result<Self, String> {
        self.inner
            .swap_endian(word_bytes.map(|w| w as usize))
            .map(|inner| Self { inner })
            .map_err(|e| e.to_string())
    }

    /// Decodes buffer as strict UTF-8.
    #[cfg(feature = "text")]
    pub fn to_utf8(&self) -> Result<String, String> {
        self.inner.to_utf8().map_err(|e| e.to_string())
    }

    /// Encodes buffer as standard Base64.
    #[cfg(feature = "encodings")]
    pub fn to_base64(&self) -> String {
        self.inner.to_base64()
    }

    /// Converts buffer as big-endian unsigned integer to decimal.
    #[cfg(feature = "numbers")]
    pub fn to_decimal(&self) -> String {
        self.inner.to_decimal()
    }

    /// Returns a new `Hex` XORed with a repeating hex key.
    #[cfg(feature = "bitwise")]
    pub fn xor_hex_key(&self, key_hex: String) -> Result<Self, String> {
        let key = CoreHex::parse_with(&key_hex, OddNibbleMode::Reject).map_err(|e| e.to_string())?;
        xor_repeating(self.inner.as_bytes(), key.as_bytes())
            .map(|b| Self { inner: CoreHex::from_bytes(b) })
            .map_err(|e| e.to_string())
    }

    /// Formats a 16-byte buffer as a hyphenated UUID.
    #[cfg(feature = "net")]
    pub fn to_uuid(&self) -> Result<String, String> {
        self.inner.to_uuid().map_err(|e| e.to_string())
    }

    /// Computes IEEE 802.3 CRC-32.
    #[cfg(feature = "checksum")]
    pub fn crc32(&self) -> u32 {
        self.inner.crc32()
    }

    /// Inspects buffer metadata and plausible formats.
    #[cfg(feature = "inspect")]
    pub fn inspect(&self) -> JsHexInspection {
        self.inner.inspect().into()
    }
}