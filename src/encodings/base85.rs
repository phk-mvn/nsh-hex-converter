use crate::error::HexError;
use crate::hex::Hex;

const Z85_ALPHABET: &[u8; 85] =
    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#";

/// Encodes bytes as Ascii85 (with optional `<~...~>` framing).
pub fn encode_ascii85(bytes: &[u8], framed: bool) -> String {
    let mut out = String::with_capacity(bytes.len() * 5 / 4 + 8);
    if framed {
        out.push_str("<~");
    }

    for chunk in bytes.chunks(4) {
        if chunk.len() == 4 && chunk == [0, 0, 0, 0] {
            out.push('z');
            continue;
        }

        let mut buf = [0u8; 4];
        buf[..chunk.len()].copy_from_slice(chunk);
        let mut val = u32::from_be_bytes(buf);

        let mut digits = [0u8; 5];
        for i in (0..5).rev() {
            digits[i] = (val % 85) as u8 + 33;
            val /= 85;
        }
        for &d in &digits[..chunk.len() + 1] {
            out.push(d as char);
        }
    }

    if framed {
        out.push_str("~>");
    }
    out
}

/// Decodes Ascii85 (optional `<~...~>` framing, supports `z` zero-compression).
pub fn decode_ascii85(input: &str) -> Result<Vec<u8>, HexError> {
    let trimmed = input.trim();
    let body = trimmed
        .strip_prefix("<~")
        .and_then(|s| s.strip_suffix("~>"))
        .unwrap_or(trimmed);

    let mut out = Vec::with_capacity(body.len() * 4 / 5);
    let mut group = Vec::with_capacity(5);

    for (idx, b) in body.bytes().enumerate() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'z' {
            if !group.is_empty() {
                return Err(HexError::InvalidFormat {
                    context: "Ascii85",
                    detail: format!("unexpected 'z' inside group at index {idx}"),
                });
            }
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        if !(b'!'..=b'u').contains(&b) {
            return Err(HexError::InvalidFormat {
                context: "Ascii85",
                detail: format!("invalid character '{}' at index {idx}", b as char),
            });
        }
        group.push((b - 33) as u64);
        if group.len() == 5 {
            let val = decode_base85_group(&group, "Ascii85")?;
            out.extend_from_slice(&val.to_be_bytes());
            group.clear();
        }
    }

    if !group.is_empty() {
        if group.len() == 1 {
            return Err(HexError::InvalidFormat {
                context: "Ascii85",
                detail: "dangling single character in final group".to_owned(),
            });
        }
        let emit_bytes = group.len() - 1;
        while group.len() < 5 {
            group.push(84);
        }
        let val = decode_base85_group(&group, "Ascii85")?;
        out.extend_from_slice(&val.to_be_bytes()[..emit_bytes]);
    }

    Ok(out)
}

/// Encodes bytes as Z85 (ZeroMQ Base85; requires byte length divisible by 4).
pub fn encode_z85(bytes: &[u8]) -> Result<String, HexError> {
    if !bytes.len().is_multiple_of(4) {
        return Err(HexError::InvalidLength {
            expected: "multiple of 4 bytes for Z85",
            actual: bytes.len(),
        });
    }

    let mut out = String::with_capacity(bytes.len() * 5 / 4);
    for chunk in bytes.chunks_exact(4) {
        let mut val = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let mut digits = [0u8; 5];
        for i in (0..5).rev() {
            digits[i] = Z85_ALPHABET[(val % 85) as usize];
            val /= 85;
        }
        for &d in &digits {
            out.push(d as char);
        }
    }
    Ok(out)
}

/// Decodes a Z85 string (requires character count divisible by 5).
pub fn decode_z85(input: &str) -> Result<Vec<u8>, HexError> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if !clean.len().is_multiple_of(5) {
        return Err(HexError::InvalidFormat {
            context: "Z85",
            detail: "Z85 length must be a multiple of 5".to_owned(),
        });
    }

    let mut out = Vec::with_capacity(clean.len() * 4 / 5);
    for (chunk_idx, chunk) in clean.chunks_exact(5).enumerate() {
        let mut group = [0u64; 5];
        for (i, &b) in chunk.iter().enumerate() {
            let pos = Z85_ALPHABET
                .iter()
                .position(|&c| c == b)
                .ok_or_else(|| HexError::InvalidFormat {
                    context: "Z85",
                    detail: format!(
                        "invalid character '{}' at index {}",
                        b as char,
                        chunk_idx * 5 + i
                    ),
                })?;
            group[i] = pos as u64;
        }
        let val = decode_base85_group(&group, "Z85")?;
        out.extend_from_slice(&val.to_be_bytes());
    }
    Ok(out)
}

fn decode_base85_group(digits: &[u64], context: &'static str) -> Result<u32, HexError> {
    let mut acc: u64 = 0;
    for &d in digits {
        acc = acc * 85 + d;
    }
    u32::try_from(acc).map_err(|_| HexError::Overflow { target: context })
}

impl Hex {
    /// Encodes bytes as Ascii85.
    pub fn to_ascii85(&self, framed: bool) -> String {
        encode_ascii85(&self.bytes, framed)
    }

    /// Decodes Ascii85 into a `Hex` buffer.
    pub fn from_ascii85(input: &str) -> Result<Self, HexError> {
        decode_ascii85(input).map(Self::from_bytes)
    }

    /// Encodes bytes as Z85 (length must be divisible by 4).
    pub fn to_z85(&self) -> Result<String, HexError> {
        encode_z85(&self.bytes)
    }

    /// Decodes Z85 into a `Hex` buffer.
    pub fn from_z85(input: &str) -> Result<Self, HexError> {
        decode_z85(input).map(Self::from_bytes)
    }
}