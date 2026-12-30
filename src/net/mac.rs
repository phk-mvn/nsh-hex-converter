use crate::bytes::{OddNibbleMode, decode_flexible, encode, encode_upper};
use crate::error::HexError;
use crate::hex::Hex;

/// Formatting style for MAC-48 addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MacFormat {
    #[default]
    ColonLower,
    ColonUpper,
    DashLower,
    DashUpper,
    CiscoDotLower,
    CiscoDotUpper,
    CompactLower,
    CompactUpper,
}

/// Parses a MAC-48 address (`aa:bb:cc:dd:ee:ff`, `aa-bb-cc-dd-ee-ff`, `aabb.ccdd.eeff`, or raw hex).
pub fn parse_mac(input: &str) -> Result<[u8; 6], HexError> {
    let cleaned = input.trim().replace('.', "");
    let bytes = decode_flexible(&cleaned, OddNibbleMode::Reject)?;
    bytes.try_into().map_err(|v: Vec<u8>| HexError::InvalidLength {
        expected: "6 bytes for MAC-48",
        actual: v.len(),
    })
}

/// Formats 6 bytes as a MAC-48 address in the requested style.
pub fn format_mac(bytes: &[u8], format: MacFormat) -> Result<String, HexError> {
    if bytes.len() != 6 {
        return Err(HexError::InvalidLength {
            expected: "6 bytes for MAC-48",
            actual: bytes.len(),
        });
    }
    let hex = match format {
        MacFormat::ColonLower
        | MacFormat::DashLower
        | MacFormat::CiscoDotLower
        | MacFormat::CompactLower => encode(bytes),
        MacFormat::ColonUpper
        | MacFormat::DashUpper
        | MacFormat::CiscoDotUpper
        | MacFormat::CompactUpper => encode_upper(bytes),
    };

    Ok(match format {
        MacFormat::CompactLower | MacFormat::CompactUpper => hex,
        MacFormat::ColonLower | MacFormat::ColonUpper => join_pairs(&hex, ':'),
        MacFormat::DashLower | MacFormat::DashUpper => join_pairs(&hex, '-'),
        MacFormat::CiscoDotLower | MacFormat::CiscoDotUpper => {
            format!("{}.{}.{}", &hex[0..4], &hex[4..8], &hex[8..12])
        }
    })
}

/// Converts a 6-byte MAC-48 address into an 8-byte EUI-64 identifier.
pub fn mac_to_eui64(mac: &[u8], modified_ipv6: bool) -> Result<[u8; 8], HexError> {
    if mac.len() != 6 {
        return Err(HexError::InvalidLength {
            expected: "6 bytes for MAC-48",
            actual: mac.len(),
        });
    }
    let mut out = [mac[0], mac[1], mac[2], 0xff, 0xfe, mac[3], mac[4], mac[5]];
    if modified_ipv6 {
        out[0] ^= 0x02;
    }
    Ok(out)
}

/// Extracts a 6-byte MAC-48 address from an 8-byte EUI-64 identifier.
pub fn eui64_to_mac(eui64: &[u8], modified_ipv6: bool) -> Result<[u8; 6], HexError> {
    if eui64.len() != 8 {
        return Err(HexError::InvalidLength {
            expected: "8 bytes for EUI-64",
            actual: eui64.len(),
        });
    }
    if eui64[3] != 0xff || eui64[4] != 0xfe {
        return Err(HexError::InvalidFormat {
            context: "EUI-64",
            detail: "missing 0xfffe middle bytes".to_owned(),
        });
    }
    let first = if modified_ipv6 {
        eui64[0] ^ 0x02
    } else {
        eui64[0]
    };
    Ok([first, eui64[1], eui64[2], eui64[5], eui64[6], eui64[7]])
}

fn join_pairs(hex: &str, sep: char) -> String {
    let mut out = String::with_capacity(17);
    for (idx, chunk) in hex.as_bytes().chunks_exact(2).enumerate() {
        if idx > 0 {
            out.push(sep);
        }
        out.push(chunk[0] as char);
        out.push(chunk[1] as char);
    }
    out
}

impl Hex {
    /// Formats a 6-byte buffer as a MAC-48 address.
    pub fn to_mac(&self, format: MacFormat) -> Result<String, HexError> {
        format_mac(&self.bytes, format)
    }

    /// Parses a MAC-48 string into a 6-byte `Hex` buffer.
    pub fn from_mac(input: &str) -> Result<Self, HexError> {
        parse_mac(input).map(|arr| Self::from_bytes(arr.to_vec()))
    }
}