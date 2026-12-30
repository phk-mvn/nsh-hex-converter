use crate::error::HexError;
use crate::hex::Hex;

/// Converts an arbitrary-length big-endian unsigned byte slice into a decimal string.
pub fn bytes_to_decimal(bytes: &[u8]) -> String {
    let trimmed = match bytes.iter().position(|&b| b != 0) {
        Some(pos) => &bytes[pos..],
        None => return "0".to_owned(),
    };

    let mut digits = Vec::<u8>::with_capacity(trimmed.len() * 241 / 100 + 1);
    for &byte in trimmed {
        let mut carry = byte as u32;
        for d in &mut digits {
            carry += (*d as u32) << 8;
            *d = (carry % 10) as u8;
            carry /= 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }

    digits.into_iter().rev().map(|d| char::from(b'0' + d)).collect()
}

/// Converts an arbitrary-length little-endian unsigned byte slice into a decimal string.
pub fn bytes_to_decimal_le(bytes: &[u8]) -> String {
    let be: Vec<u8> = bytes.iter().copied().rev().collect();
    bytes_to_decimal(&be)
}

/// Parses an arbitrary-length unsigned decimal string (with optional `_` separators) into big-endian bytes.
pub fn decimal_to_bytes(input: &str) -> Result<Vec<u8>, HexError> {
    let trimmed = input.trim().strip_prefix('+').unwrap_or(input.trim());
    if trimmed.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let mut clean = Vec::with_capacity(trimmed.len());
    for (idx, ch) in trimmed.char_indices() {
        if ch == '_' {
            continue;
        }
        if !ch.is_ascii_digit() {
            return Err(HexError::InvalidFormat {
                context: "decimal",
                detail: format!("invalid character '{ch}' at index {idx}"),
            });
        }
        clean.push(ch as u8 - b'0');
    }

    if clean.is_empty() {
        return Err(HexError::EmptyInput);
    }
    if clean.iter().all(|&d| d == 0) {
        return Ok(vec![0]);
    }

    let mut bytes = Vec::<u8>::with_capacity(clean.len() * 42 / 100 + 1);
    for d in clean {
        let mut carry = d as u32;
        for b in &mut bytes {
            carry += (*b as u32) * 10;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }

    bytes.reverse();
    Ok(bytes)
}

impl Hex {
    /// Converts the buffer as an arbitrary-precision big-endian unsigned integer to decimal.
    pub fn to_decimal(&self) -> String {
        bytes_to_decimal(&self.bytes)
    }

    /// Parses an arbitrary-precision unsigned decimal string into a big-endian `Hex` buffer.
    pub fn from_decimal(input: &str) -> Result<Self, HexError> {
        decimal_to_bytes(input).map(Self::from_bytes)
    }
}