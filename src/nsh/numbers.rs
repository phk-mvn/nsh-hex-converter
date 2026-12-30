use nsh_core::prelude::*;

#[cfg(feature = "bitwise")]
use crate::bitwise::{
    bit_and, bit_not, bit_or, bit_xor, popcount, reverse_bits, rotate_left, rotate_right,
    shift_left, shift_right, xor_repeating,
};
#[cfg(feature = "numbers")]
use crate::numbers::{
    bytes_to_decimal, bytes_to_decimal_le, bytes_to_f16, bytes_to_f32, bytes_to_f64, bytes_to_i8,
    bytes_to_i16, bytes_to_i32, bytes_to_i64, bytes_to_i128, bytes_to_u8, bytes_to_u16,
    bytes_to_u32, bytes_to_u64, bytes_to_u128, decimal_to_bytes, decimal_to_packed_bcd,
    decimal_to_unpacked_bcd, decode_sleb128, decode_uleb128, encode_sleb128, encode_uleb128,
    f16_to_bytes, f32_to_bytes, f64_to_bytes, i8_to_bytes, i16_to_bytes, i32_to_bytes,
    i64_to_bytes, i128_to_bytes, inspect_f16, inspect_f32, inspect_f64, packed_bcd_to_decimal,
    u8_to_bytes, u16_to_bytes, u32_to_bytes, u64_to_bytes, u128_to_bytes, unpacked_bcd_to_decimal,
    zigzag_decode_128, zigzag_encode_128,
};
#[cfg(feature = "numbers")]
use crate::nsh::types::{JsEndian, JsFloatInfo, JsSlebResult, JsUlebResult};

/// Integer, arbitrary-precision BigNum, IEEE-754 float, varint, and BCD conversions.
#[cfg(feature = "numbers")]
#[module]
pub struct Numbers;

#[cfg(feature = "numbers")]
#[module]
impl Numbers {
    /// Encodes `u8` (`0..=255`) as 1 byte.
    pub fn from_u8(value: u16) -> Result<Vec<u8>, String> {
        let v = u8::try_from(value).map_err(|_| format!("value {value} out of u8 range (0..=255)"))?;
        Ok(u8_to_bytes(v, Default::default()).to_vec())
    }
    /// Decodes 1 byte as `u8`.
    pub fn to_u8(bytes: Vec<u8>) -> Result<u16, String> {
        bytes_to_u8(&bytes, Default::default())
            .map(|v| v as u16)
            .map_err(|e| e.to_string())
    }
    /// Encodes `i8` (`-128..=127`) as 1 byte.
    pub fn from_i8(value: i16) -> Result<Vec<u8>, String> {
        let v = i8::try_from(value).map_err(|_| format!("value {value} out of i8 range (-128..=127)"))?;
        Ok(i8_to_bytes(v, Default::default()).to_vec())
    }
    /// Decodes 1 byte as `i8`.
    pub fn to_i8(bytes: Vec<u8>) -> Result<i16, String> {
        bytes_to_i8(&bytes, Default::default())
            .map(|v| v as i16)
            .map_err(|e| e.to_string())
    }
    /// Encodes `u16` in the given byte order.
    pub fn from_u16(value: u16, endian: Option<JsEndian>) -> Vec<u8> {
        u16_to_bytes(value, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 2 bytes as `u16`.
    pub fn to_u16(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<u16, String> {
        bytes_to_u16(&bytes, endian.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }
    /// Encodes `i16` in the given byte order.
    pub fn from_i16(value: i16, endian: Option<JsEndian>) -> Vec<u8> {
        i16_to_bytes(value, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 2 bytes as `i16`.
    pub fn to_i16(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<i16, String> {
        bytes_to_i16(&bytes, endian.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }
    /// Encodes `u32` in the given byte order.
    pub fn from_u32(value: u32, endian: Option<JsEndian>) -> Vec<u8> {
        u32_to_bytes(value, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 4 bytes as `u32`.
    pub fn to_u32(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<u32, String> {
        bytes_to_u32(&bytes, endian.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }
    /// Encodes `i32` in the given byte order.
    pub fn from_i32(value: i32, endian: Option<JsEndian>) -> Vec<u8> {
        i32_to_bytes(value, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 4 bytes as `i32`.
    pub fn to_i32(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<i32, String> {
        bytes_to_i32(&bytes, endian.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }
    /// Encodes a decimal string as 8-byte `u64` (lossless in JS).
    pub fn from_u64(decimal: String, endian: Option<JsEndian>) -> Result<Vec<u8>, String> {
        let v: u64 = decimal.trim().parse().map_err(|e| format!("invalid u64: {e}"))?;
        Ok(u64_to_bytes(v, endian.map(Into::into).unwrap_or_default()).to_vec())
    }
    /// Decodes 8 bytes as a `u64` decimal string.
    pub fn to_u64(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<String, String> {
        bytes_to_u64(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }
    /// Encodes a decimal string as 8-byte `i64` (lossless in JS).
    pub fn from_i64(decimal: String, endian: Option<JsEndian>) -> Result<Vec<u8>, String> {
        let v: i64 = decimal.trim().parse().map_err(|e| format!("invalid i64: {e}"))?;
        Ok(i64_to_bytes(v, endian.map(Into::into).unwrap_or_default()).to_vec())
    }
    /// Decodes 8 bytes as an `i64` decimal string.
    pub fn to_i64(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<String, String> {
        bytes_to_i64(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }
    /// Encodes a decimal string as 16-byte `u128`.
    pub fn from_u128(decimal: String, endian: Option<JsEndian>) -> Result<Vec<u8>, String> {
        let v: u128 = decimal.trim().parse().map_err(|e| format!("invalid u128: {e}"))?;
        Ok(u128_to_bytes(v, endian.map(Into::into).unwrap_or_default()).to_vec())
    }
    /// Decodes 16 bytes as a `u128` decimal string.
    pub fn to_u128(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<String, String> {
        bytes_to_u128(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }
    /// Encodes a decimal string as 16-byte `i128`.
    pub fn from_i128(decimal: String, endian: Option<JsEndian>) -> Result<Vec<u8>, String> {
        let v: i128 = decimal.trim().parse().map_err(|e| format!("invalid i128: {e}"))?;
        Ok(i128_to_bytes(v, endian.map(Into::into).unwrap_or_default()).to_vec())
    }
    /// Decodes 16 bytes as an `i128` decimal string.
    pub fn to_i128(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<String, String> {
        bytes_to_i128(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }

    /// Converts arbitrary-length unsigned bytes to a decimal string.
    pub fn to_decimal(bytes: Vec<u8>, endian: Option<JsEndian>) -> String {
        match endian.unwrap_or(JsEndian::Big) {
            JsEndian::Big => bytes_to_decimal(&bytes),
            JsEndian::Little => bytes_to_decimal_le(&bytes),
        }
    }

    /// Parses an arbitrary-length unsigned decimal string into big-endian bytes.
    pub fn from_decimal(decimal: String) -> Result<Vec<u8>, String> {
        decimal_to_bytes(&decimal).map_err(|e| e.to_string())
    }

    /// Encodes a number as 2-byte IEEE-754 binary16 (`f16`).
    pub fn from_f16(value: f64, endian: Option<JsEndian>) -> Vec<u8> {
        f16_to_bytes(value as f32, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 2-byte IEEE-754 binary16 (`f16`).
    pub fn to_f16(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<f64, String> {
        bytes_to_f16(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v as f64)
            .map_err(|e| e.to_string())
    }
    /// Encodes a number as 4-byte IEEE-754 `f32`.
    pub fn from_f32(value: f64, endian: Option<JsEndian>) -> Vec<u8> {
        f32_to_bytes(value as f32, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 4-byte IEEE-754 `f32`.
    pub fn to_f32(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<f64, String> {
        bytes_to_f32(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(|v| v as f64)
            .map_err(|e| e.to_string())
    }
    /// Encodes a number as 8-byte IEEE-754 `f64`.
    pub fn from_f64(value: f64, endian: Option<JsEndian>) -> Vec<u8> {
        f64_to_bytes(value, endian.map(Into::into).unwrap_or_default()).to_vec()
    }
    /// Decodes 8-byte IEEE-754 `f64`.
    pub fn to_f64(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<f64, String> {
        bytes_to_f64(&bytes, endian.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }
    /// Decomposes 2-byte IEEE-754 `f16` bits.
    pub fn inspect_f16(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<JsFloatInfo, String> {
        inspect_f16(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }
    /// Decomposes 4-byte IEEE-754 `f32` bits.
    pub fn inspect_f32(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<JsFloatInfo, String> {
        inspect_f32(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }
    /// Decomposes 8-byte IEEE-754 `f64` bits.
    pub fn inspect_f64(bytes: Vec<u8>, endian: Option<JsEndian>) -> Result<JsFloatInfo, String> {
        inspect_f64(&bytes, endian.map(Into::into).unwrap_or_default())
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Encodes an unsigned decimal integer (`u128`) as ULEB128 bytes.
    pub fn encode_uleb128(decimal: String) -> Result<Vec<u8>, String> {
        let v: u128 = decimal.trim().parse().map_err(|e| format!("invalid u128: {e}"))?;
        Ok(encode_uleb128(v))
    }
    /// Decodes ULEB128 varint bytes.
    pub fn decode_uleb128(bytes: Vec<u8>) -> Result<JsUlebResult, String> {
        decode_uleb128(&bytes)
            .map(|(value, consumed)| JsUlebResult {
                value: value.to_string(),
                bytes_consumed: consumed as u32,
            })
            .map_err(|e| e.to_string())
    }
    /// Encodes a signed decimal integer (`i128`) as SLEB128 bytes.
    pub fn encode_sleb128(decimal: String) -> Result<Vec<u8>, String> {
        let v: i128 = decimal.trim().parse().map_err(|e| format!("invalid i128: {e}"))?;
        Ok(encode_sleb128(v))
    }
    /// Decodes SLEB128 varint bytes.
    pub fn decode_sleb128(bytes: Vec<u8>) -> Result<JsSlebResult, String> {
        decode_sleb128(&bytes)
            .map(|(value, consumed)| JsSlebResult {
                value: value.to_string(),
                bytes_consumed: consumed as u32,
            })
            .map_err(|e| e.to_string())
    }
    /// ZigZag-encodes a signed decimal string (`i128`) into an unsigned decimal string.
    pub fn zigzag_encode(decimal: String) -> Result<String, String> {
        let v: i128 = decimal.trim().parse().map_err(|e| format!("invalid i128: {e}"))?;
        Ok(zigzag_encode_128(v).to_string())
    }
    /// ZigZag-decodes an unsigned decimal string (`u128`) back to signed decimal.
    pub fn zigzag_decode(decimal: String) -> Result<String, String> {
        let v: u128 = decimal.trim().parse().map_err(|e| format!("invalid u128: {e}"))?;
        Ok(zigzag_decode_128(v).to_string())
    }

    /// Encodes decimal digits as packed BCD bytes.
    pub fn to_packed_bcd(decimal: String) -> Result<Vec<u8>, String> {
        decimal_to_packed_bcd(&decimal).map_err(|e| e.to_string())
    }
    /// Decodes packed BCD bytes to a decimal string.
    pub fn from_packed_bcd(bytes: Vec<u8>) -> Result<String, String> {
        packed_bcd_to_decimal(&bytes).map_err(|e| e.to_string())
    }
    /// Encodes decimal digits as unpacked BCD bytes.
    pub fn to_unpacked_bcd(decimal: String) -> Result<Vec<u8>, String> {
        decimal_to_unpacked_bcd(&decimal).map_err(|e| e.to_string())
    }
    /// Decodes unpacked BCD bytes to a decimal string.
    pub fn from_unpacked_bcd(bytes: Vec<u8>) -> Result<String, String> {
        unpacked_bcd_to_decimal(&bytes).map_err(|e| e.to_string())
    }
}

/// Byte-buffer bitwise operations.
#[cfg(feature = "bitwise")]
#[module]
pub struct Bitwise;

#[cfg(feature = "bitwise")]
#[module]
impl Bitwise {
    /// Bitwise AND over two equal-length byte buffers.
    pub fn and(a: Vec<u8>, b: Vec<u8>) -> Result<Vec<u8>, String> {
        bit_and(&a, &b).map_err(|e| e.to_string())
    }
    /// Bitwise OR over two equal-length byte buffers.
    pub fn or(a: Vec<u8>, b: Vec<u8>) -> Result<Vec<u8>, String> {
        bit_or(&a, &b).map_err(|e| e.to_string())
    }
    /// Bitwise XOR over two equal-length byte buffers.
    pub fn xor(a: Vec<u8>, b: Vec<u8>) -> Result<Vec<u8>, String> {
        bit_xor(&a, &b).map_err(|e| e.to_string())
    }
    /// Bitwise XOR of `data` against a repeating `key`.
    pub fn xor_repeating(data: Vec<u8>, key: Vec<u8>) -> Result<Vec<u8>, String> {
        xor_repeating(&data, &key).map_err(|e| e.to_string())
    }
    /// Bitwise NOT of every byte.
    pub fn not(bytes: Vec<u8>) -> Vec<u8> {
        bit_not(&bytes)
    }
    /// Shifts all bits left across the buffer.
    pub fn shift_left(bytes: Vec<u8>, bits: u32) -> Vec<u8> {
        shift_left(&bytes, bits as usize)
    }
    /// Shifts all bits right across the buffer.
    pub fn shift_right(bytes: Vec<u8>, bits: u32) -> Vec<u8> {
        shift_right(&bytes, bits as usize)
    }
    /// Rotates all bits left across the buffer.
    pub fn rotate_left(bytes: Vec<u8>, bits: u32) -> Vec<u8> {
        rotate_left(&bytes, bits as usize)
    }
    /// Rotates all bits right across the buffer.
    pub fn rotate_right(bytes: Vec<u8>, bits: u32) -> Vec<u8> {
        rotate_right(&bytes, bits as usize)
    }
    /// Reverses bit order per byte or across the whole buffer.
    pub fn reverse_bits(bytes: Vec<u8>, whole_buffer: Option<bool>) -> Vec<u8> {
        reverse_bits(&bytes, whole_buffer.unwrap_or(false))
    }
    /// Counts total set (`1`) bits.
    pub fn popcount(bytes: Vec<u8>) -> u32 {
        popcount(&bytes) as u32
    }
}