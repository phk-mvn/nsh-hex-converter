use crate::error::HexError;
use crate::hex::Hex;

const STD_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Encodes bytes as standard padded Base64.
pub fn encode_base64(bytes: &[u8]) -> String {
    encode_base64_with(bytes, false, true)
}

/// Encodes bytes as unpadded URL-safe Base64.
pub fn encode_base64_url(bytes: &[u8]) -> String {
    encode_base64_with(bytes, true, false)
}

/// Encodes bytes as Base64 with configurable URL-safe alphabet and `=` padding.
pub fn encode_base64_with(bytes: &[u8], url_safe: bool, padded: bool) -> String {
    let alphabet = if url_safe { URL_ALPHABET } else { STD_ALPHABET };
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;

        out.push(alphabet[((n >> 18) & 0x3f) as usize] as char);
        out.push(alphabet[((n >> 12) & 0x3f) as usize] as char);

        match chunk.len() {
            3 => {
                out.push(alphabet[((n >> 6) & 0x3f) as usize] as char);
                out.push(alphabet[(n & 0x3f) as usize] as char);
            }
            2 => {
                out.push(alphabet[((n >> 6) & 0x3f) as usize] as char);
                if padded {
                    out.push('=');
                }
            }
            1 => {
                if padded {
                    out.push_str("==");
                }
            }
            _ => unreachable!(),
        }
    }

    out
}

/// Decodes standard Base64 (ignores whitespace; trailing `=` optional).
pub fn decode_base64(input: &str) -> Result<Vec<u8>, HexError> {
    decode_base64_inner(input)
}

/// Decodes URL-safe Base64 (also accepts standard `+`/`/` if mixed).
pub fn decode_base64_url(input: &str) -> Result<Vec<u8>, HexError> {
    decode_base64_inner(input)
}

fn decode_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

fn decode_base64_inner(input: &str) -> Result<Vec<u8>, HexError> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.is_empty() {
        return Ok(Vec::new());
    }

    let stripped = clean
        .strip_suffix(b"==")
        .or_else(|| clean.strip_suffix(b"="))
        .unwrap_or(&clean);

    if stripped.len() % 4 == 1 {
        return Err(HexError::InvalidFormat {
            context: "Base64",
            detail: "invalid Base64 length".to_owned(),
        });
    }

    let mut vals = Vec::with_capacity(stripped.len());
    for (idx, &b) in stripped.iter().enumerate() {
        let v = decode_val(b).ok_or_else(|| HexError::InvalidFormat {
            context: "Base64",
            detail: format!("invalid character '{}' at index {idx}", b as char),
        })?;
        vals.push(v);
    }

    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        match chunk.len() {
            4 => {
                let n = ((chunk[0] as u32) << 18)
                    | ((chunk[1] as u32) << 12)
                    | ((chunk[2] as u32) << 6)
                    | (chunk[3] as u32);
                out.push((n >> 16) as u8);
                out.push((n >> 8) as u8);
                out.push(n as u8);
            }
            3 => {
                let n = ((chunk[0] as u32) << 18)
                    | ((chunk[1] as u32) << 12)
                    | ((chunk[2] as u32) << 6);
                out.push((n >> 16) as u8);
                out.push((n >> 8) as u8);
            }
            2 => {
                let n = ((chunk[0] as u32) << 18) | ((chunk[1] as u32) << 12);
                out.push((n >> 16) as u8);
            }
            _ => unreachable!(),
        }
    }

    Ok(out)
}

impl Hex {
    /// Encodes bytes as standard Base64.
    pub fn to_base64(&self) -> String {
        encode_base64(&self.bytes)
    }

    /// Encodes bytes as unpadded Base64URL.
    pub fn to_base64_url(&self) -> String {
        encode_base64_url(&self.bytes)
    }

    /// Decodes a Base64 or Base64URL string into a `Hex` buffer.
    pub fn from_base64(input: &str) -> Result<Self, HexError> {
        decode_base64(input).map(Self::from_bytes)
    }
}