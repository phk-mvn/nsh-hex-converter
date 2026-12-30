use crate::error::HexError;
use crate::hex::Hex;

/// Computes bitwise AND over two equal-length byte slices.
pub fn bit_and(a: &[u8], b: &[u8]) -> Result<Vec<u8>, HexError> {
    ensure_same_len(a, b)?;
    Ok(a.iter().zip(b).map(|(&x, &y)| x & y).collect())
}

/// Computes bitwise OR over two equal-length byte slices.
pub fn bit_or(a: &[u8], b: &[u8]) -> Result<Vec<u8>, HexError> {
    ensure_same_len(a, b)?;
    Ok(a.iter().zip(b).map(|(&x, &y)| x | y).collect())
}

/// Computes bitwise XOR over two equal-length byte slices.
pub fn bit_xor(a: &[u8], b: &[u8]) -> Result<Vec<u8>, HexError> {
    ensure_same_len(a, b)?;
    Ok(a.iter().zip(b).map(|(&x, &y)| x ^ y).collect())
}

/// Computes bitwise XOR of `data` against a repeating `key`.
pub fn xor_repeating(data: &[u8], key: &[u8]) -> Result<Vec<u8>, HexError> {
    if key.is_empty() {
        return Err(HexError::EmptyInput);
    }
    Ok(data
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ key[i % key.len()])
        .collect())
}

/// Computes bitwise NOT of every byte.
pub fn bit_not(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|&b| !b).collect()
}

/// Shifts all bits left across the big-endian byte buffer, filling with zeros.
pub fn shift_left(bytes: &[u8], bits: usize) -> Vec<u8> {
    if bytes.is_empty() || bits == 0 {
        return bytes.to_vec();
    }
    let total_bits = bytes.len() * 8;
    if bits >= total_bits {
        return vec![0u8; bytes.len()];
    }

    let byte_shift = bits / 8;
    let bit_shift = (bits % 8) as u32;
    let mut out = vec![0u8; bytes.len()];

    for (i, slot) in out.iter_mut().enumerate() {
        let src = i + byte_shift;
        let hi = if src < bytes.len() {
            bytes[src] << bit_shift
        } else {
            0
        };
        let lo = if bit_shift > 0 && src + 1 < bytes.len() {
            bytes[src + 1] >> (8 - bit_shift)
        } else {
            0
        };
        *slot = hi | lo;
    }
    out
}

/// Shifts all bits right across the big-endian byte buffer, filling with zeros.
pub fn shift_right(bytes: &[u8], bits: usize) -> Vec<u8> {
    if bytes.is_empty() || bits == 0 {
        return bytes.to_vec();
    }
    let total_bits = bytes.len() * 8;
    if bits >= total_bits {
        return vec![0u8; bytes.len()];
    }

    let byte_shift = bits / 8;
    let bit_shift = (bits % 8) as u32;
    let mut out = vec![0u8; bytes.len()];

    for (i, slot) in out.iter_mut().enumerate() {
        let lo = if i >= byte_shift {
            bytes[i - byte_shift] >> bit_shift
        } else {
            0
        };
        let hi = if bit_shift > 0 && i > byte_shift {
            bytes[i - byte_shift - 1] << (8 - bit_shift)
        } else {
            0
        };
        *slot = hi | lo;
    }
    out
}

/// Rotates all bits left across the buffer.
pub fn rotate_left(bytes: &[u8], bits: usize) -> Vec<u8> {
    if bytes.is_empty() {
        return Vec::new();
    }
    let total = bytes.len() * 8;
    let k = bits % total;
    if k == 0 {
        return bytes.to_vec();
    }
    let left = shift_left(bytes, k);
    let right = shift_right(bytes, total - k);
    left.into_iter().zip(right).map(|(a, b)| a | b).collect()
}

/// Rotates all bits right across the buffer.
pub fn rotate_right(bytes: &[u8], bits: usize) -> Vec<u8> {
    if bytes.is_empty() {
        return Vec::new();
    }
    let total = bytes.len() * 8;
    let k = bits % total;
    if k == 0 {
        return bytes.to_vec();
    }
    let right = shift_right(bytes, k);
    let left = shift_left(bytes, total - k);
    left.into_iter().zip(right).map(|(a, b)| a | b).collect()
}

/// Reverses bit order within each byte or across the whole buffer.
pub fn reverse_bits(bytes: &[u8], whole_buffer: bool) -> Vec<u8> {
    if whole_buffer {
        bytes.iter().rev().map(|&b| b.reverse_bits()).collect()
    } else {
        bytes.iter().map(|&b| b.reverse_bits()).collect()
    }
}

/// Counts total set (`1`) bits in the byte slice.
pub fn popcount(bytes: &[u8]) -> usize {
    bytes.iter().map(|&b| b.count_ones() as usize).sum()
}

fn ensure_same_len(a: &[u8], b: &[u8]) -> Result<(), HexError> {
    if a.len() != b.len() {
        return Err(HexError::InvalidFormat {
            context: "bitwise operation",
            detail: format!("length mismatch: {} bytes vs {} bytes", a.len(), b.len()),
        });
    }
    Ok(())
}

impl Hex {
    /// Returns a new `Hex` with bitwise NOT applied.
    pub fn bit_not(&self) -> Self {
        Self::from_bytes(bit_not(&self.bytes))
    }

    /// Returns a new `Hex` XORed with a repeating `key`.
    pub fn xor_repeating(&self, key: &[u8]) -> Result<Self, HexError> {
        xor_repeating(&self.bytes, key).map(Self::from_bytes)
    }

    /// Returns the total number of set bits.
    pub fn popcount(&self) -> usize {
        popcount(&self.bytes)
    }
}