use crate::bytes::{OddNibbleMode, decode_flexible, encode};
use crate::error::HexError;
use crate::hex::Hex;

/// UUID variant field as defined by RFC 4122 / RFC 9562.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidVariant {
    Ncs,
    Rfc4122,
    Microsoft,
    Future,
}

/// Decoded metadata for a 16-byte UUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UuidInfo {
    pub version: u8,
    pub variant: UuidVariant,
}

/// Formats 16 big-endian bytes as a standard hyphenated UUID string (`8-4-4-4-12`).
pub fn bytes_to_uuid(bytes: &[u8]) -> Result<String, HexError> {
    if bytes.len() != 16 {
        return Err(HexError::InvalidLength {
            expected: "16 bytes for UUID",
            actual: bytes.len(),
        });
    }
    Ok(format!(
        "{}-{}-{}-{}-{}",
        encode(&bytes[0..4]),
        encode(&bytes[4..6]),
        encode(&bytes[6..8]),
        encode(&bytes[8..10]),
        encode(&bytes[10..16]),
    ))
}

/// Parses a UUID string (`8-4-4-4-12`, `{...}`, `urn:uuid:...`, or 32 hex digits) into 16 big-endian bytes.
pub fn uuid_to_bytes(input: &str) -> Result<[u8; 16], HexError> {
    let trimmed = input.trim();
    let stripped = trimmed
        .strip_prefix("urn:uuid:")
        .or_else(|| trimmed.strip_prefix("URN:UUID:"))
        .unwrap_or(trimmed);
    let bytes = decode_flexible(stripped, OddNibbleMode::Reject)?;
    bytes.try_into().map_err(|v: Vec<u8>| HexError::InvalidLength {
        expected: "16 bytes for UUID",
        actual: v.len(),
    })
}

/// Formats 16 RFC 4122 bytes using Microsoft mixed-endian GUID field ordering.
pub fn bytes_to_guid_ms(bytes: &[u8]) -> Result<String, HexError> {
    let be: [u8; 16] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "16 bytes for GUID",
        actual: bytes.len(),
    })?;
    let mixed = swap_guid_fields(be);
    bytes_to_uuid(&mixed)
}

/// Parses a Microsoft mixed-endian GUID string back into 16 RFC 4122 big-endian bytes.
pub fn guid_ms_to_bytes(input: &str) -> Result<[u8; 16], HexError> {
    let mixed = uuid_to_bytes(input)?;
    Ok(swap_guid_fields(mixed))
}

/// Extracts version and variant metadata from 16 UUID bytes.
pub fn inspect_uuid(bytes: &[u8]) -> Result<UuidInfo, HexError> {
    if bytes.len() != 16 {
        return Err(HexError::InvalidLength {
            expected: "16 bytes for UUID",
            actual: bytes.len(),
        });
    }
    let version = bytes[6] >> 4;
    let var_byte = bytes[8];
    let variant = if (var_byte & 0x80) == 0 {
        UuidVariant::Ncs
    } else if (var_byte & 0xc0) == 0x80 {
        UuidVariant::Rfc4122
    } else if (var_byte & 0xe0) == 0xc0 {
        UuidVariant::Microsoft
    } else {
        UuidVariant::Future
    };
    Ok(UuidInfo { version, variant })
}

fn swap_guid_fields(mut b: [u8; 16]) -> [u8; 16] {
    b[0..4].reverse();
    b[4..6].reverse();
    b[6..8].reverse();
    b
}

impl Hex {
    /// Formats a 16-byte buffer as a hyphenated UUID.
    pub fn to_uuid(&self) -> Result<String, HexError> {
        bytes_to_uuid(&self.bytes)
    }

    /// Parses a UUID string into a 16-byte `Hex` buffer.
    pub fn from_uuid(input: &str) -> Result<Self, HexError> {
        uuid_to_bytes(input).map(|arr| Self::from_bytes(arr.to_vec()))
    }
}