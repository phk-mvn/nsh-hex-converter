use crate::error::HexError;
use crate::hex::Hex;

/// Encodes a UTF-8 string into bytes.
pub fn utf8_to_bytes(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

/// Decodes bytes as a strict UTF-8 string.
pub fn bytes_to_utf8(bytes: &[u8]) -> Result<String, HexError> {
    String::from_utf8(bytes.to_vec()).map_err(|e| HexError::InvalidFormat {
        context: "UTF-8",
        detail: e.to_string(),
    })
}

/// Decodes bytes as a lossy UTF-8 string, replacing invalid sequences with U+FFFD.
pub fn bytes_to_utf8_lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Validates and returns ASCII bytes (0x00..=0x7F).
pub fn ascii_to_bytes(text: &str) -> Result<Vec<u8>, HexError> {
    if !text.is_ascii() {
        return Err(HexError::InvalidFormat {
            context: "ASCII",
            detail: "input contains non-ASCII characters".to_owned(),
        });
    }
    Ok(text.as_bytes().to_vec())
}

/// Decodes bytes as strict ASCII (rejects any byte >= 0x80).
pub fn bytes_to_ascii(bytes: &[u8]) -> Result<String, HexError> {
    if let Some((idx, &b)) = bytes.iter().enumerate().find(|(_, b)| !b.is_ascii()) {
        return Err(HexError::InvalidFormat {
            context: "ASCII",
            detail: format!("non-ASCII byte 0x{b:02x} at index {idx}"),
        });
    }
    Ok(bytes.iter().map(|&b| b as char).collect())
}

/// Formats bytes as printable ASCII (`0x20..=0x7E`), substituting `replacement` elsewhere.
pub fn bytes_to_ascii_printable(bytes: &[u8], replacement: char) -> String {
    bytes
        .iter()
        .map(|&b| if (0x20..=0x7e).contains(&b) { b as char } else { replacement })
        .collect()
}

/// Encodes text as UTF-16LE bytes.
pub fn utf16le_to_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Encodes text as UTF-16BE bytes.
pub fn utf16be_to_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect()
}

/// Decodes UTF-16LE bytes into a string.
pub fn bytes_to_utf16le(bytes: &[u8]) -> Result<String, HexError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(HexError::InvalidLength {
            expected: "even byte count for UTF-16LE",
            actual: bytes.len(),
        });
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).map_err(|e| HexError::InvalidFormat {
        context: "UTF-16LE",
        detail: e.to_string(),
    })
}

/// Decodes UTF-16BE bytes into a string.
pub fn bytes_to_utf16be(bytes: &[u8]) -> Result<String, HexError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(HexError::InvalidLength {
            expected: "even byte count for UTF-16BE",
            actual: bytes.len(),
        });
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).map_err(|e| HexError::InvalidFormat {
        context: "UTF-16BE",
        detail: e.to_string(),
    })
}

/// Encodes text as UTF-32LE bytes.
pub fn utf32le_to_bytes(text: &str) -> Vec<u8> {
    text.chars()
        .flat_map(|ch| (ch as u32).to_le_bytes())
        .collect()
}

/// Encodes text as UTF-32BE bytes.
pub fn utf32be_to_bytes(text: &str) -> Vec<u8> {
    text.chars()
        .flat_map(|ch| (ch as u32).to_be_bytes())
        .collect()
}

/// Decodes UTF-32LE bytes into a string.
pub fn bytes_to_utf32le(bytes: &[u8]) -> Result<String, HexError> {
    decode_utf32(bytes, true)
}

/// Decodes UTF-32BE bytes into a string.
pub fn bytes_to_utf32be(bytes: &[u8]) -> Result<String, HexError> {
    decode_utf32(bytes, false)
}

fn decode_utf32(bytes: &[u8], little_endian: bool) -> Result<String, HexError> {
    if !bytes.len().is_multiple_of(4) {
        return Err(HexError::InvalidLength {
            expected: "multiple of 4 bytes for UTF-32",
            actual: bytes.len(),
        });
    }
    let mut out = String::with_capacity(bytes.len() / 4);
    for (idx, chunk) in bytes.chunks_exact(4).enumerate() {
        let code = if little_endian {
            u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
        } else {
            u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
        };
        let ch = char::from_u32(code).ok_or_else(|| HexError::InvalidFormat {
            context: "UTF-32",
            detail: format!("invalid Unicode scalar value 0x{code:08x} at unit {idx}"),
        })?;
        out.push(ch);
    }
    Ok(out)
}

/// Formats Unicode scalar values of `text` as `U+XXXX` tokens.
pub fn text_to_code_points(text: &str) -> Vec<String> {
    text.chars()
        .map(|ch| format!("U+{:04X}", ch as u32))
        .collect()
}

/// Parses `U+XXXX` / `0xXXXX` / hex code point tokens into UTF-8 text.
pub fn code_points_to_text(input: &str) -> Result<String, HexError> {
    let mut out = String::new();
    for token in input.split(|c: char| c.is_ascii_whitespace() || c == ',' || c == ';') {
        let t = token.trim();
        if t.is_empty() {
            continue;
        }
        let hex = t
            .strip_prefix("U+")
            .or_else(|| t.strip_prefix("u+"))
            .or_else(|| t.strip_prefix("0x"))
            .or_else(|| t.strip_prefix("0X"))
            .unwrap_or(t);
        let code = u32::from_str_radix(hex, 16).map_err(|_| HexError::InvalidFormat {
            context: "code point",
            detail: format!("invalid code point '{t}'"),
        })?;
        let ch = char::from_u32(code).ok_or_else(|| HexError::InvalidFormat {
            context: "code point",
            detail: format!("0x{code:x} is not a valid Unicode scalar value"),
        })?;
        out.push(ch);
    }
    Ok(out)
}

impl Hex {
    /// Creates a `Hex` buffer from UTF-8 text.
    pub fn from_utf8(text: &str) -> Self {
        Self::from_bytes(utf8_to_bytes(text))
    }

    /// Decodes the buffer as strict UTF-8.
    pub fn to_utf8(&self) -> Result<String, HexError> {
        bytes_to_utf8(&self.bytes)
    }

    /// Decodes the buffer as lossy UTF-8.
    pub fn to_utf8_lossy(&self) -> String {
        bytes_to_utf8_lossy(&self.bytes)
    }

    /// Decodes the buffer as strict ASCII.
    pub fn to_ascii(&self) -> Result<String, HexError> {
        bytes_to_ascii(&self.bytes)
    }

    /// Formats the buffer as printable ASCII with `replacement` for control/non-ASCII bytes.
    pub fn to_ascii_printable(&self, replacement: char) -> String {
        bytes_to_ascii_printable(&self.bytes, replacement)
    }

    /// Creates a `Hex` buffer from UTF-16LE bytes of `text`.
    pub fn from_utf16le(text: &str) -> Self {
        Self::from_bytes(utf16le_to_bytes(text))
    }

    /// Creates a `Hex` buffer from UTF-16BE bytes of `text`.
    pub fn from_utf16be(text: &str) -> Self {
        Self::from_bytes(utf16be_to_bytes(text))
    }

    /// Decodes the buffer as UTF-16LE.
    pub fn to_utf16le(&self) -> Result<String, HexError> {
        bytes_to_utf16le(&self.bytes)
    }

    /// Decodes the buffer as UTF-16BE.
    pub fn to_utf16be(&self) -> Result<String, HexError> {
        bytes_to_utf16be(&self.bytes)
    }

    /// Decodes the buffer as UTF-32LE.
    pub fn to_utf32le(&self) -> Result<String, HexError> {
        bytes_to_utf32le(&self.bytes)
    }

    /// Decodes the buffer as UTF-32BE.
    pub fn to_utf32be(&self) -> Result<String, HexError> {
        bytes_to_utf32be(&self.bytes)
    }
}