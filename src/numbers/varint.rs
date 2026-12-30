use crate::error::HexError;

/// Encodes an unsigned integer using ULEB128 variable-length encoding.
pub fn encode_uleb128(mut value: u128) -> Vec<u8> {
    let mut out = Vec::with_capacity(19);
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
    out
}

/// Decodes a ULEB128 varint, returning `(value, bytes_consumed)`.
pub fn decode_uleb128(bytes: &[u8]) -> Result<(u128, usize), HexError> {
    if bytes.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let mut result: u128 = 0;
    let mut shift: u32 = 0;

    for (idx, &byte) in bytes.iter().enumerate() {
        let low = (byte & 0x7f) as u128;
        if shift >= 128 || (shift == 126 && low > 3) {
            return Err(HexError::Overflow { target: "u128 ULEB128" });
        }
        result |= low << shift;
        if (byte & 0x80) == 0 {
            return Ok((result, idx + 1));
        }
        shift += 7;
    }

    Err(HexError::InvalidFormat {
        context: "ULEB128",
        detail: "unterminated varint (missing byte without continuation bit)".to_owned(),
    })
}

/// Encodes a signed integer using SLEB128 variable-length encoding.
pub fn encode_sleb128(mut value: i128) -> Vec<u8> {
    let mut out = Vec::with_capacity(19);
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        } else {
            out.push(byte | 0x80);
        }
    }
    out
}

/// Decodes an SLEB128 varint, returning `(value, bytes_consumed)`.
pub fn decode_sleb128(bytes: &[u8]) -> Result<(i128, usize), HexError> {
    if bytes.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let mut result: i128 = 0;
    let mut shift: u32 = 0;

    for (idx, &byte) in bytes.iter().enumerate() {
        if shift >= 128 {
            return Err(HexError::Overflow { target: "i128 SLEB128" });
        }
        result |= ((byte & 0x7f) as i128) << shift;
        shift += 7;
        if (byte & 0x80) == 0 {
            if shift < 128 && (byte & 0x40) != 0 {
                result |= !0i128 << shift;
            }
            return Ok((result, idx + 1));
        }
    }

    Err(HexError::InvalidFormat {
        context: "SLEB128",
        detail: "unterminated varint".to_owned(),
    })
}

/// Encodes a signed 64-bit integer with Protobuf ZigZag mapping.
pub fn zigzag_encode_64(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)) as u64
}

/// Decodes a ZigZag-encoded 64-bit unsigned integer back to `i64`.
pub fn zigzag_decode_64(n: u64) -> i64 {
    ((n >> 1) as i64) ^ -((n & 1) as i64)
}

/// Encodes a signed 128-bit integer with ZigZag mapping.
pub fn zigzag_encode_128(n: i128) -> u128 {
    ((n << 1) ^ (n >> 127)) as u128
}

/// Decodes a ZigZag-encoded 128-bit unsigned integer back to `i128`.
pub fn zigzag_decode_128(n: u128) -> i128 {
    ((n >> 1) as i128) ^ -((n & 1) as i128)
}