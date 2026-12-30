use crate::error::HexError;
use crate::hex::Hex;

/// Encodes bytes into an 8-bit-per-byte binary string with optional separator.
pub fn encode_binary(bytes: &[u8], separator: &str) -> String {
    let mut out = String::with_capacity(bytes.len() * (8 + separator.len()));
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && !separator.is_empty() {
            out.push_str(separator);
        }
        for shift in (0..8).rev() {
            out.push(if (b >> shift) & 1 == 1 { '1' } else { '0' });
        }
    }
    out
}

/// Decodes a binary string (ignores `0b`/`0B` prefixes, whitespace, `_`, `-`, `,`, `:`).
pub fn decode_binary(input: &str, pad_left: bool) -> Result<Vec<u8>, HexError> {
    let mut bits = Vec::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch.is_ascii_whitespace() || matches!(ch, '_' | '-' | ',' | ':' | ';') {
            continue;
        }
        if ch == '0' && matches!(chars.peek(), Some('b' | 'B')) {
            chars.next();
            continue;
        }
        match ch {
            '0' => bits.push(0u8),
            '1' => bits.push(1u8),
            _ => {
                return Err(HexError::InvalidFormat {
                    context: "binary",
                    detail: format!("invalid binary character '{ch}'"),
                });
            }
        }
    }

    let rem = bits.len() % 8;
    if rem != 0 {
        if pad_left {
            bits.splice(0..0, std::iter::repeat_n(0u8, 8 - rem));
        } else {
            return Err(HexError::InvalidFormat {
                context: "binary",
                detail: format!("bit length ({}) is not a multiple of 8", bits.len()),
            });
        }
    }

    Ok(bits
        .chunks_exact(8)
        .map(|chunk| chunk.iter().fold(0u8, |acc, &bit| (acc << 1) | bit))
        .collect())
}

/// Encodes each byte into a 3-digit octal representation with optional separator.
pub fn encode_octal(bytes: &[u8], separator: &str) -> String {
    let mut out = String::with_capacity(bytes.len() * (3 + separator.len()));
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && !separator.is_empty() {
            out.push_str(separator);
        }
        out.push(char::from(b'0' + (b >> 6)));
        out.push(char::from(b'0' + ((b >> 3) & 0b111)));
        out.push(char::from(b'0' + (b & 0b111)));
    }
    out
}

/// Decodes 3-digit-per-byte octal groups (separated or packed, optional `0o` prefix).
pub fn decode_octal(input: &str) -> Result<Vec<u8>, HexError> {
    let has_delimiters = input
        .chars()
        .any(|c| c.is_ascii_whitespace() || matches!(c, ',' | ':' | '-' | ';'));

    if has_delimiters {
        let mut out = Vec::new();
        for token in input.split(|c: char| c.is_ascii_whitespace() || matches!(c, ',' | ':' | '-' | ';')) {
            let t = token.trim();
            if t.is_empty() {
                continue;
            }
            let digits = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")).unwrap_or(t);
            let val = u16::from_str_radix(digits, 8).map_err(|_| HexError::InvalidFormat {
                context: "octal",
                detail: format!("invalid octal byte '{t}'"),
            })?;
            let byte = u8::try_from(val).map_err(|_| HexError::Overflow { target: "u8" })?;
            out.push(byte);
        }
        return Ok(out);
    }

    let s = input.strip_prefix("0o").or_else(|| input.strip_prefix("0O")).unwrap_or(input);
    if !s.len().is_multiple_of(3) {
        return Err(HexError::InvalidFormat {
            context: "octal",
            detail: "packed octal input must have a multiple of 3 digits per byte".to_owned(),
        });
    }
    let mut out = Vec::with_capacity(s.len() / 3);
    for chunk in s.as_bytes().chunks_exact(3) {
        let str_chunk = std::str::from_utf8(chunk).map_err(|_| HexError::InvalidFormat {
            context: "octal",
            detail: "non-ASCII digit".to_owned(),
        })?;
        let val = u16::from_str_radix(str_chunk, 8).map_err(|_| HexError::InvalidFormat {
            context: "octal",
            detail: format!("invalid octal byte '{str_chunk}'"),
        })?;
        out.push(u8::try_from(val).map_err(|_| HexError::Overflow { target: "u8" })?);
    }
    Ok(out)
}

impl Hex {
    /// Formats bytes as 8-bit binary groups.
    pub fn to_binary(&self, separator: &str) -> String {
        encode_binary(&self.bytes, separator)
    }

    /// Parses binary bits into a `Hex` buffer.
    pub fn from_binary(input: &str, pad_left: bool) -> Result<Self, HexError> {
        decode_binary(input, pad_left).map(Self::from_bytes)
    }

    /// Formats bytes as 3-digit octal groups.
    pub fn to_octal(&self, separator: &str) -> String {
        encode_octal(&self.bytes, separator)
    }

    /// Parses octal byte groups into a `Hex` buffer.
    pub fn from_octal(input: &str) -> Result<Self, HexError> {
        decode_octal(input).map(Self::from_bytes)
    }
}