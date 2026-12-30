use crate::error::HexError;
use crate::hex::Hex;

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// Encodes bytes using the Bitcoin Base58 alphabet.
pub fn encode_base58(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    let zeros = bytes.iter().take_while(|&&b| b == 0).count();
    let mut digits = Vec::<u8>::with_capacity(bytes.len() * 138 / 100 + 1);

    for &byte in &bytes[zeros..] {
        let mut carry = byte as u32;
        for d in &mut digits {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }

    let mut out = String::with_capacity(zeros + digits.len());
    for _ in 0..zeros {
        out.push('1');
    }
    for &d in digits.iter().rev() {
        out.push(ALPHABET[d as usize] as char);
    }
    out
}

/// Decodes a Bitcoin Base58 string into bytes.
pub fn decode_base58(input: &str) -> Result<Vec<u8>, HexError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let zeros = trimmed.bytes().take_while(|&b| b == b'1').count();
    let mut bytes = Vec::<u8>::with_capacity(trimmed.len() * 733 / 1000 + 1);

    for (idx, raw) in trimmed.bytes().enumerate().skip(zeros) {
        let val = ALPHABET
            .iter()
            .position(|&c| c == raw)
            .ok_or_else(|| HexError::InvalidFormat {
                context: "Base58",
                detail: format!("invalid character '{}' at index {idx}", raw as char),
            })? as u32;

        let mut carry = val;
        for b in &mut bytes {
            carry += (*b as u32) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }

    let mut out = vec![0u8; zeros];
    out.extend(bytes.into_iter().rev());
    Ok(out)
}

impl Hex {
    /// Encodes bytes using Bitcoin Base58.
    pub fn to_base58(&self) -> String {
        encode_base58(&self.bytes)
    }

    /// Decodes Bitcoin Base58 into a `Hex` buffer.
    pub fn from_base58(input: &str) -> Result<Self, HexError> {
        decode_base58(input).map(Self::from_bytes)
    }
}