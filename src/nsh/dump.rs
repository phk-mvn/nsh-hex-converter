use nsh_core::prelude::*;

#[cfg(feature = "checksum")]
use crate::checksum::{
    adler32, crc8, crc8_maxim, crc16_ccitt_false, crc16_modbus, crc16_xmodem, crc32,
    internet_checksum, lrc8, sum8, xor8,
};
#[cfg(feature = "dump")]
use crate::dump::{diff_bytes, find_pattern, hexdump, hexdump_lines, undump};
#[cfg(feature = "inspect")]
use crate::inspect::{inspect_bytes, shannon_entropy};
#[cfg(feature = "dump")]
use crate::nsh::types::{JsByteDiff, JsHexDumpLine, JsHexDumpOptions};
#[cfg(feature = "inspect")]
use crate::nsh::types::JsHexInspection;

/// Canonical hexdump, undump, byte-diff, and wildcard pattern scanning.
#[cfg(feature = "dump")]
#[module]
pub struct Dump;

#[cfg(feature = "dump")]
#[module]
impl Dump {
    /// Formats bytes as a canonical `hexdump -C` string.
    pub fn format(bytes: Vec<u8>, options: Option<JsHexDumpOptions>) -> String {
        hexdump(&bytes, &options.map(Into::into).unwrap_or_default())
    }

    /// Formats bytes into structured hexdump lines for UI rendering.
    pub fn lines(bytes: Vec<u8>, options: Option<JsHexDumpOptions>) -> Vec<JsHexDumpLine> {
        hexdump_lines(&bytes, &options.map(Into::into).unwrap_or_default())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Parses `hexdump -C` or `xxd` output back into raw bytes.
    pub fn undump(input: String) -> Result<Vec<u8>, String> {
        undump(&input).map_err(|e| e.to_string())
    }

    /// Computes a byte-by-byte diff between two buffers.
    pub fn diff(left: Vec<u8>, right: Vec<u8>) -> Vec<JsByteDiff> {
        diff_bytes(&left, &right).into_iter().map(Into::into).collect()
    }

    /// Finds all byte offsets matching a hex wildcard pattern (e.g. `"4D 5A ?? 00"`).
    pub fn find_pattern(haystack: Vec<u8>, pattern: String) -> Result<Vec<u32>, String> {
        find_pattern(&haystack, &pattern)
            .map(|offsets| offsets.into_iter().map(|o| o as u32).collect())
            .map_err(|e| e.to_string())
    }
}

/// CRC and protocol checksum calculations.
#[cfg(feature = "checksum")]
#[module]
pub struct Checksum;

#[cfg(feature = "checksum")]
#[module]
impl Checksum {
    /// CRC-8/SMBUS (`poly = 0x07`).
    pub fn crc8(bytes: Vec<u8>) -> u16 {
        crc8(&bytes) as u16
    }
    /// CRC-8/MAXIM-DOW.
    pub fn crc8_maxim(bytes: Vec<u8>) -> u16 {
        crc8_maxim(&bytes) as u16
    }
    /// CRC-16/MODBUS.
    pub fn crc16_modbus(bytes: Vec<u8>) -> u16 {
        crc16_modbus(&bytes)
    }
    /// CRC-16/CCITT-FALSE.
    pub fn crc16_ccitt_false(bytes: Vec<u8>) -> u16 {
        crc16_ccitt_false(&bytes)
    }
    /// CRC-16/XMODEM.
    pub fn crc16_xmodem(bytes: Vec<u8>) -> u16 {
        crc16_xmodem(&bytes)
    }
    /// IEEE 802.3 CRC-32.
    pub fn crc32(bytes: Vec<u8>) -> u32 {
        crc32(&bytes)
    }
    /// Adler-32 checksum.
    pub fn adler32(bytes: Vec<u8>) -> u32 {
        adler32(&bytes)
    }
    /// 8-bit XOR parity checksum.
    pub fn xor8(bytes: Vec<u8>) -> u16 {
        xor8(&bytes) as u16
    }
    /// Wrapping 8-bit byte sum.
    pub fn sum8(bytes: Vec<u8>) -> u16 {
        sum8(&bytes) as u16
    }
    /// Modbus ASCII LRC (two's complement of `sum8`).
    pub fn lrc8(bytes: Vec<u8>) -> u16 {
        lrc8(&bytes) as u16
    }
    /// RFC 1071 16-bit Internet checksum.
    pub fn internet_checksum(bytes: Vec<u8>) -> u16 {
        internet_checksum(&bytes)
    }
}

/// Buffer statistics, Shannon entropy, and format heuristics.
#[cfg(feature = "inspect")]
#[module]
pub struct Inspect;

#[cfg(feature = "inspect")]
#[module]
impl Inspect {
    /// Inspects bytes and suggests plausible interpretations.
    pub fn analyze(bytes: Vec<u8>) -> JsHexInspection {
        inspect_bytes(&bytes).into()
    }

    /// Computes Shannon entropy in bits per byte (`0.0..=8.0`).
    pub fn shannon_entropy(bytes: Vec<u8>) -> f64 {
        shannon_entropy(&bytes)
    }
}