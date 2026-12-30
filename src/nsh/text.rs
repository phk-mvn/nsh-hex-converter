use nsh_core::prelude::*;

#[cfg(feature = "encodings")]
use crate::encodings::{
    Base32Variant, decode_ascii85, decode_base32_with, decode_base58, decode_base64,
    decode_base64_url, decode_binary, decode_octal, decode_z85, encode_ascii85, encode_base32_with,
    encode_base58, encode_base64, encode_base64_url, encode_base64_with, encode_binary,
    encode_octal, encode_z85,
};
#[cfg(feature = "text")]
use crate::text::{
    ascii_to_bytes, bytes_to_ascii, bytes_to_ascii_printable, bytes_to_utf8, bytes_to_utf8_lossy,
    bytes_to_utf16be, bytes_to_utf16le, bytes_to_utf32be, bytes_to_utf32le, code_points_to_text,
    text_to_code_points, utf8_to_bytes, utf16be_to_bytes, utf16le_to_bytes, utf32be_to_bytes,
    utf32le_to_bytes,
};

/// Text and Unicode encoding conversions.
#[cfg(feature = "text")]
#[module]
pub struct TextCodec;

#[cfg(feature = "text")]
#[module]
impl TextCodec {
    /// Encodes a UTF-8 string into bytes.
    pub fn from_utf8(text: String) -> Vec<u8> {
        utf8_to_bytes(&text)
    }

    /// Decodes bytes as strict UTF-8.
    pub fn to_utf8(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_utf8(&bytes).map_err(|e| e.to_string())
    }

    /// Decodes bytes as lossy UTF-8.
    pub fn to_utf8_lossy(bytes: Vec<u8>) -> String {
        bytes_to_utf8_lossy(&bytes)
    }

    /// Validates and encodes ASCII text into bytes.
    pub fn from_ascii(text: String) -> Result<Vec<u8>, String> {
        ascii_to_bytes(&text).map_err(|e| e.to_string())
    }

    /// Decodes bytes as strict ASCII.
    pub fn to_ascii(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_ascii(&bytes).map_err(|e| e.to_string())
    }

    /// Formats bytes as printable ASCII (`replacement` defaults to `"."`).
    pub fn to_ascii_printable(bytes: Vec<u8>, replacement: Option<String>) -> String {
        let ch = replacement.and_then(|s| s.chars().next()).unwrap_or('.');
        bytes_to_ascii_printable(&bytes, ch)
    }

    /// Encodes text as UTF-16LE bytes.
    pub fn from_utf16le(text: String) -> Vec<u8> {
        utf16le_to_bytes(&text)
    }

    /// Decodes UTF-16LE bytes into text.
    pub fn to_utf16le(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_utf16le(&bytes).map_err(|e| e.to_string())
    }

    /// Encodes text as UTF-16BE bytes.
    pub fn from_utf16be(text: String) -> Vec<u8> {
        utf16be_to_bytes(&text)
    }

    /// Decodes UTF-16BE bytes into text.
    pub fn to_utf16be(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_utf16be(&bytes).map_err(|e| e.to_string())
    }

    /// Encodes text as UTF-32LE bytes.
    pub fn from_utf32le(text: String) -> Vec<u8> {
        utf32le_to_bytes(&text)
    }

    /// Decodes UTF-32LE bytes into text.
    pub fn to_utf32le(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_utf32le(&bytes).map_err(|e| e.to_string())
    }

    /// Encodes text as UTF-32BE bytes.
    pub fn from_utf32be(text: String) -> Vec<u8> {
        utf32be_to_bytes(&text)
    }

    /// Decodes UTF-32BE bytes into text.
    pub fn to_utf32be(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_utf32be(&bytes).map_err(|e| e.to_string())
    }

    /// Formats Unicode scalar values of `text` as `U+XXXX` tokens.
    pub fn to_code_points(text: String) -> Vec<String> {
        text_to_code_points(&text)
    }

    /// Parses `U+XXXX` / `0xXXXX` code points into UTF-8 text.
    pub fn from_code_points(input: String) -> Result<String, String> {
        code_points_to_text(&input).map_err(|e| e.to_string())
    }
}

/// Binary, octal, Base32, Base58, Base64, and Base85 conversions.
#[cfg(feature = "encodings")]
#[module]
pub struct Encoding;

#[cfg(feature = "encodings")]
#[module]
impl Encoding {
    /// Encodes bytes into 8-bit binary groups.
    pub fn to_binary(bytes: Vec<u8>, separator: Option<String>) -> String {
        encode_binary(&bytes, separator.as_deref().unwrap_or(""))
    }

    /// Decodes binary bits into bytes.
    pub fn from_binary(input: String, pad_left: Option<bool>) -> Result<Vec<u8>, String> {
        decode_binary(&input, pad_left.unwrap_or(false)).map_err(|e| e.to_string())
    }

    /// Encodes bytes into 3-digit octal groups.
    pub fn to_octal(bytes: Vec<u8>, separator: Option<String>) -> String {
        encode_octal(&bytes, separator.as_deref().unwrap_or(""))
    }

    /// Decodes octal byte groups into bytes.
    pub fn from_octal(input: String) -> Result<Vec<u8>, String> {
        decode_octal(&input).map_err(|e| e.to_string())
    }

    /// Encodes bytes as standard Base64.
    pub fn to_base64(bytes: Vec<u8>) -> String {
        encode_base64(&bytes)
    }

    /// Encodes bytes as unpadded Base64URL.
    pub fn to_base64_url(bytes: Vec<u8>) -> String {
        encode_base64_url(&bytes)
    }

    /// Encodes bytes as Base64 with explicit alphabet and padding flags.
    pub fn to_base64_with(bytes: Vec<u8>, url_safe: bool, padded: bool) -> String {
        encode_base64_with(&bytes, url_safe, padded)
    }

    /// Decodes standard Base64.
    pub fn from_base64(input: String) -> Result<Vec<u8>, String> {
        decode_base64(&input).map_err(|e| e.to_string())
    }

    /// Decodes URL-safe Base64.
    pub fn from_base64_url(input: String) -> Result<Vec<u8>, String> {
        decode_base64_url(&input).map_err(|e| e.to_string())
    }

    /// Encodes bytes as Base32 (standard or extended hex alphabet).
    pub fn to_base32(bytes: Vec<u8>, hex_alphabet: Option<bool>, padded: Option<bool>) -> String {
        let variant = if hex_alphabet.unwrap_or(false) {
            Base32Variant::Hex
        } else {
            Base32Variant::Standard
        };
        encode_base32_with(&bytes, variant, padded.unwrap_or(true))
    }

    /// Decodes Base32 (standard or extended hex alphabet).
    pub fn from_base32(input: String, hex_alphabet: Option<bool>) -> Result<Vec<u8>, String> {
        let variant = if hex_alphabet.unwrap_or(false) {
            Base32Variant::Hex
        } else {
            Base32Variant::Standard
        };
        decode_base32_with(&input, variant).map_err(|e| e.to_string())
    }

    /// Encodes bytes as Bitcoin Base58.
    pub fn to_base58(bytes: Vec<u8>) -> String {
        encode_base58(&bytes)
    }

    /// Decodes Bitcoin Base58 into bytes.
    pub fn from_base58(input: String) -> Result<Vec<u8>, String> {
        decode_base58(&input).map_err(|e| e.to_string())
    }

    /// Encodes bytes as Ascii85 (`framed` wraps with `<~...~>`).
    pub fn to_ascii85(bytes: Vec<u8>, framed: Option<bool>) -> String {
        encode_ascii85(&bytes, framed.unwrap_or(false))
    }

    /// Decodes Ascii85 into bytes.
    pub fn from_ascii85(input: String) -> Result<Vec<u8>, String> {
        decode_ascii85(&input).map_err(|e| e.to_string())
    }

    /// Encodes bytes as Z85 (byte length must be a multiple of 4).
    pub fn to_z85(bytes: Vec<u8>) -> Result<String, String> {
        encode_z85(&bytes).map_err(|e| e.to_string())
    }

    /// Decodes Z85 into bytes.
    pub fn from_z85(input: String) -> Result<Vec<u8>, String> {
        decode_z85(&input).map_err(|e| e.to_string())
    }
}