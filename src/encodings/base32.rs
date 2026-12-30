use crate::error::HexError;
use crate::hex::Hex;

const STD_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const HEX_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHIJKLMNOPQRSTUV";

/// RFC 4648 Base32 alphabet variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Base32Variant {
    #[default]
    Standard,
    Hex,
}

/// Encodes bytes as standard padded Base32.
pub fn encode_base32(bytes: &[u8]) -> String {
    encode_base32_with(bytes, Base32Variant::Standard, true)
}

/// Encodes bytes as Base32 with explicit variant and `=` padding.
pub fn encode_base32_with(bytes: &[u8], variant: Base32Variant, padded: bool) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let alphabet = match variant {
        Base32Variant::Standard => STD_ALPHABET,
        Base32Variant::Hex => HEX_ALPHABET,
    };

    let mut out = String::with_capacity(bytes.len().div_ceil(5) * 8);
    let mut buf: u64 = 0;
    let mut bits: u32 = 0;

    for &b in bytes {
        buf = (buf << 8) | (b as u64);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(alphabet[((buf >> bits) & 0x1f) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(alphabet[((buf << (5 - bits)) & 0x1f) as usize] as char);
    }

    if padded {
        while out.len() % 8 != 0 {
            out.push('=');
        }
    }

    out
}

/// Decodes standard Base32 (case-insensitive, ignores whitespace).
pub fn decode_base32(input: &str) -> Result<Vec<u8>, HexError> {
    decode_base32_with(input, Base32Variant::Standard)
}

/// Decodes Base32 with explicit variant (case-insensitive, ignores whitespace).
pub fn decode_base32_with(input: &str, variant: Base32Variant) -> Result<Vec<u8>, HexError> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.is_empty() {
        return Ok(Vec::new());
    }

    let stripped = clean.trim_ascii_end_eq();
    if matches!(stripped.len() % 8, 1 | 3 | 6) {
        return Err(HexError::InvalidFormat {
            context: "Base32",
            detail: "invalid Base32 length".to_owned(),
        });
    }

    let mut out = Vec::with_capacity(stripped.len() * 5 / 8);
    let mut buf: u64 = 0;
    let mut bits: u32 = 0;

    for (idx, &raw) in stripped.iter().enumerate() {
        let up = raw.to_ascii_uppercase();
        let val = match variant {
            Base32Variant::Standard => match up {
                b'A'..=b'Z' => Some(up - b'A'),
                b'2'..=b'7' => Some(up - b'2' + 26),
                _ => None,
            },
            Base32Variant::Hex => match up {
                b'0'..=b'9' => Some(up - b'0'),
                b'A'..=b'V' => Some(up - b'A' + 10),
                _ => None,
            },
        }
        .ok_or_else(|| HexError::InvalidFormat {
            context: "Base32",
            detail: format!("invalid character '{}' at index {idx}", raw as char),
        })?;

        buf = (buf << 5) | (val as u64);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }

    Ok(out)
}

trait TrimEq {
    fn trim_ascii_end_eq(&self) -> &[u8];
}

impl TrimEq for [u8] {
    fn trim_ascii_end_eq(&self) -> &[u8] {
        let mut end = self.len();
        while end > 0 && self[end - 1] == b'=' {
            end -= 1;
        }
        &self[..end]
    }
}

impl Hex {
    /// Encodes bytes as standard padded Base32.
    pub fn to_base32(&self) -> String {
        encode_base32(&self.bytes)
    }

    /// Decodes standard Base32 into a `Hex` buffer.
    pub fn from_base32(input: &str) -> Result<Self, HexError> {
        decode_base32(input).map(Self::from_bytes)
    }
}