use crate::hex::Hex;

/// Summary metadata and heuristic format hints for a byte buffer.
#[derive(Debug, Clone, PartialEq)]
pub struct HexInspection {
    pub byte_length: usize,
    pub bit_length: usize,
    pub zero_bytes: usize,
    pub printable_ascii_bytes: usize,
    pub shannon_entropy: f64,
    pub is_valid_utf8: bool,
    pub is_valid_ascii: bool,
    pub possible_formats: Vec<String>,
}

/// Computes Shannon entropy in bits per byte (`0.0..=8.0`).
pub fn shannon_entropy(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in bytes {
        counts[b as usize] += 1;
    }
    let len = bytes.len() as f64;
    let mut entropy = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            entropy -= p * p.log2();
        }
    }
    entropy
}

/// Inspects a byte slice and suggests plausible interpretations.
pub fn inspect_bytes(bytes: &[u8]) -> HexInspection {
    let byte_length = bytes.len();
    let bit_length = byte_length * 8;
    let zero_bytes = bytes.iter().filter(|&&b| b == 0).count();
    let printable_ascii_bytes = bytes.iter().filter(|&&b| (0x20..=0x7e).contains(&b)).count();
    let entropy = shannon_entropy(bytes);
    let is_valid_utf8 = !bytes.is_empty() && std::str::from_utf8(bytes).is_ok();
    let is_valid_ascii = !bytes.is_empty() && bytes.iter().all(|b| b.is_ascii());

    let mut possible_formats = Vec::new();
    if is_valid_utf8 {
        possible_formats.push("UTF-8 text".to_owned());
    }
    if is_valid_ascii && printable_ascii_bytes == byte_length {
        possible_formats.push("Printable ASCII".to_owned());
    }

    match byte_length {
        1 => possible_formats.push("u8 / i8".to_owned()),
        2 => possible_formats.push("u16 / i16 / f16 / RGB565".to_owned()),
        3 => possible_formats.push("RGB color (#RRGGBB)".to_owned()),
        4 => {
            possible_formats.push("u32 / i32 / f32".to_owned());
            possible_formats.push("IPv4 address".to_owned());
            possible_formats.push("RGBA / ARGB color".to_owned());
        }
        6 => possible_formats.push("MAC-48 address".to_owned()),
        8 => possible_formats.push("u64 / i64 / f64 / Unix timestamp (64-bit) / EUI-64".to_owned()),
        16 => {
            possible_formats.push("UUID / GUID (128-bit)".to_owned());
            possible_formats.push("IPv6 address".to_owned());
            possible_formats.push("u128 / i128".to_owned());
        }
        _ => {}
    }

    HexInspection {
        byte_length,
        bit_length,
        zero_bytes,
        printable_ascii_bytes,
        shannon_entropy: entropy,
        is_valid_utf8,
        is_valid_ascii,
        possible_formats,
    }
}

impl Hex {
    /// Inspects the buffer and returns statistics and format hints.
    pub fn inspect(&self) -> HexInspection {
        inspect_bytes(&self.bytes)
    }
}