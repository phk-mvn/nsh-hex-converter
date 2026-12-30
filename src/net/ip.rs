use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

use crate::error::HexError;
use crate::hex::Hex;

/// Parses an IPv4 address string into 4 network-order bytes.
pub fn ipv4_to_bytes(ip: &str) -> Result<[u8; 4], HexError> {
    Ipv4Addr::from_str(ip.trim())
        .map(|addr| addr.octets())
        .map_err(|e| HexError::InvalidFormat {
            context: "IPv4",
            detail: e.to_string(),
        })
}

/// Formats 4 bytes as a dotted-decimal IPv4 address.
pub fn bytes_to_ipv4(bytes: &[u8]) -> Result<String, HexError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "4 bytes for IPv4",
        actual: bytes.len(),
    })?;
    Ok(Ipv4Addr::from(arr).to_string())
}

/// Parses an IPv6 address string into 16 network-order bytes.
pub fn ipv6_to_bytes(ip: &str) -> Result<[u8; 16], HexError> {
    Ipv6Addr::from_str(ip.trim())
        .map(|addr| addr.octets())
        .map_err(|e| HexError::InvalidFormat {
            context: "IPv6",
            detail: e.to_string(),
        })
}

/// Formats 16 bytes as a canonical compressed IPv6 string.
pub fn bytes_to_ipv6(bytes: &[u8]) -> Result<String, HexError> {
    let arr: [u8; 16] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "16 bytes for IPv6",
        actual: bytes.len(),
    })?;
    Ok(Ipv6Addr::from(arr).to_string())
}

/// Formats 16 bytes as a full uncompressed IPv6 string (`xxxx:xxxx:...:xxxx`).
pub fn bytes_to_ipv6_expanded(bytes: &[u8]) -> Result<String, HexError> {
    let arr: [u8; 16] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "16 bytes for IPv6",
        actual: bytes.len(),
    })?;
    let segs = Ipv6Addr::from(arr).segments();
    Ok(segs
        .iter()
        .map(|s| format!("{s:04x}"))
        .collect::<Vec<_>>()
        .join(":"))
}

impl Hex {
    /// Formats a 4-byte buffer as IPv4.
    pub fn to_ipv4(&self) -> Result<String, HexError> {
        bytes_to_ipv4(&self.bytes)
    }

    /// Formats a 16-byte buffer as compressed IPv6.
    pub fn to_ipv6(&self) -> Result<String, HexError> {
        bytes_to_ipv6(&self.bytes)
    }

    /// Parses an IPv4 string into a 4-byte `Hex` buffer.
    pub fn from_ipv4(ip: &str) -> Result<Self, HexError> {
        ipv4_to_bytes(ip).map(|arr| Self::from_bytes(arr.to_vec()))
    }

    /// Parses an IPv6 string into a 16-byte `Hex` buffer.
    pub fn from_ipv6(ip: &str) -> Result<Self, HexError> {
        ipv6_to_bytes(ip).map(|arr| Self::from_bytes(arr.to_vec()))
    }
}