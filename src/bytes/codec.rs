use crate::error::HexError;
use crate::hex::Hex;

/// Letter case for formatted hexademical output
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HexCase {
    #[default]
    Lower,
    Upper
}

/// Strategy for handling an odd number of hexademical nibbles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OddNibbleMode {
    /// Reject odd-length hex input with `HexError::OddLength`
    #[default]
    Reject,
    /// Prepend a zero nibble (e.g. `"f"` -> `"0f"`)
    PadLeft,
    /// Append a zero nibble (e.g. `"f"` -> `"f0"`)
    PadRight,
}

/// Options controlling hexademical formatting
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexFormatOptions {
    pub case: HexCase,
    pub prefix: Option<String>,
    /// When `true`, `prefix` is emitted before every byte; otherwise once at the start
    pub prefix_per_byte: bool,
    pub separator: String,
    /// Number of bytes per group before inserting `separator` (`0` or `1` = every byte)
    pub group_size: usize,
    /// Minimum byte width after padding with `0x00`,
    pub pad_to_bytes: Option<usize>,
    /// Pad with `0x00` on the left when `true`, or no the right when `false`
    pub pad_left: bool,
}

impl Default for HexFormatOptions {
    fn default() -> Self {
        Self {
            case: HexCase::Lower,
            prefix: None,
            prefix_per_byte: false,
            separator: String::new(),
            group_size: 1,
            pad_to_bytes: None,
            pad_left: true
        }
    }
}

#[inline]
fn nibble_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Encodes bytes into a compact lowercase hex string
pub fn encode(bytes: &[u8]) -> String {
    encode_with(bytes, &HexFormatOptions::default())
}

/// Encodes bytes into a compact uppercase hex string
pub fn encode_upper(bytes: &[u8]) -> String {
    encode_with(
        bytes,
        &HexFormatOptions {
            case: HexCase::Upper,
            ..Default::default()
        },
    )
}

/// Encodes bytes according to `opts`
pub fn encode_with(bytes: &[u8], opts: &HexFormatOptions) -> String {
    const LOWER: &[u8; 16] = b"0123456789abcdef";
    const UPPER: &[u8; 16] = b"0123456789ABCDEF";
    let alphabet = match opts.case {
        HexCase::Lower => LOWER,
        HexCase::Upper => UPPER,
    };

    let padded: Vec<u8>;
    let slice: &[u8] = match opts.pad_to_bytes {
        Some(target_len) if bytes.len() < target_len => {
            let pad = target_len - bytes.len();
            padded = if opts.pad_left {
                let mut v = vec![0u8; pad];
                v.extend_from_slice(bytes);
                v
            } else {
                let mut v = bytes.to_vec();
                v.resize(target_len, 0u8);
                v
            };
            &padded
        }
        _ => bytes,
    };

    let group = opts.group_size.max(1);
    let mut out = String::with_capacity(slice.len() * 2 + 16);

    if let Some(prefix) = &opts.prefix
        && !opts.prefix_per_byte
    {
        out.push_str(prefix);
    }

    for (idx, &byte) in slice.iter().enumerate() {
        if idx > 0 && !opts.separator.is_empty() && idx % group == 0 {
            out.push_str(&opts.separator);
        }
        if let Some(prefix) = &opts.prefix
            && opts.prefix_per_byte
        {
            out.push_str(prefix);
        }
        out.push(alphabet[(byte >> 4) as usize] as char);
        out.push(alphabet[(byte & 0x0f) as usize] as char);
    }

    out
}

/// Decodes a strict hex string (optional single `0x`/`0X`/`#` prefix, even nibble count)
pub fn decode_strict(input: &str) -> Result<Vec<u8>, HexError> {
    let s = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .or_else(|| input.strip_prefix("#"))
        .unwrap_or(input);

    let raw = s.as_bytes();
    if raw.len() % 2 != 0 {
        return Err(HexError::OddLength { nibbles: raw.len() });
    }

    let mut out = Vec::with_capacity(raw.len() / 2);
    for (i, pair) in raw.chunks_exact(2).enumerate() {
        let hi = nibble_val(pair[0]).ok_or(HexError::InvalidHexChar {
            ch: pair[0] as char,
            position: i * 2,
        })?;
        let lo = nibble_val(pair[1]).ok_or(HexError::InvalidHexChar {
            ch: pair[1] as char,
            position: i * 2 + 1,
        })?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

/// Decodes a flexible hex string, stripping common delimiters and inline prefixes (`0x`, `\x`, `U+`, `#`, `%`)
pub fn decode_flexible(input: &str, odd_mode: OddNibbleMode) -> Result<Vec<u8>, HexError> {
    let mut nibbles = Vec::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();

    while let Some((idx, ch)) = chars.next() {
        if ch.is_ascii_whitespace()
            || matches!(
                ch,
                ':' | '-' | '_' | ',' | ';' | '{' | '}' | '[' | ']' | '(' | ')' | '#' | '%'
            )
        {
            continue;
        }

        if ch == '0' && matches!(chars.peek(), Some(&(_, 'x' | 'X'))) {
            chars.next();
            continue;
        }
        if ch == '\\' && matches!(chars.peek(), Some(&(_, 'x' | 'X'))) {
            chars.next();
            continue;
        }
        if matches!(ch, 'u' | 'U') && matches!(chars.peek(), Some(&(_, '+'))) {
            chars.next();
            continue;
        }

        if ch.is_ascii()
            && let Some(v) = nibble_val(ch as u8)
        {
            nibbles.push(v);
        } else {
            return Err(HexError::InvalidHexChar { ch, position: idx });
        }
    }

    if nibbles.len() % 2 != 0 {
        match odd_mode {
            OddNibbleMode::Reject => {
                return Err(HexError::OddLength {
                    nibbles: nibbles.len(),
                });
            }
            OddNibbleMode::PadLeft => nibbles.insert(0, 0),
            OddNibbleMode::PadRight => nibbles.push(0),
        }
    }

    Ok(nibbles
        .chunks_exact(2)
        .map(|pair| (pair[0] << 4) | pair[1])
        .collect())
}

/// Checks wether `input` contains valid hexademical data
pub fn is_valid_hex(input: &str, strict: bool) -> bool {
    if input.trim().is_empty() {
        return false;
    }
    if strict {
        decode_strict(input).is_ok()
    } else {
        decode_flexible(input, OddNibbleMode::Reject).is_ok()
    }
}

/// Parses flexible hex input and reformats it according to `opts`
pub fn normalize_hex(
    input: &str,
    odd_mode: OddNibbleMode,
    opts: &HexFormatOptions,
) -> Result<String, HexError> {
    let bytes = decode_flexible(input, odd_mode)?;
    Ok(encode_with(&bytes, opts))
}

impl Hex {
    /// Parses flexible hex input into a `Hex` buffer.
    pub fn parse(input: &str) -> Result<Self, HexError> {
        decode_flexible(input, OddNibbleMode::Reject).map(Self::from_bytes)
    }

    /// Parses flexible hex input with an explicit odd-nibble strategy.
    pub fn parse_with(input: &str, odd_mode: OddNibbleMode) -> Result<Self, HexError> {
        decode_flexible(input, odd_mode).map(Self::from_bytes)
    }

    /// Parses strict hex input into a `Hex` buffer.
    pub fn parse_strict(input: &str) -> Result<Self, HexError> {
        decode_strict(input).map(Self::from_bytes)
    }

    /// Formats as lowercase hex.
    pub fn to_hex(&self) -> String {
        encode(&self.bytes)
    }

    /// Formats as uppercase hex.
    pub fn to_hex_upper(&self) -> String {
        encode_upper(&self.bytes)
    }

    /// Formats using custom options.
    pub fn format(&self, opts: &HexFormatOptions) -> String {
        encode_with(&self.bytes, opts)
    }
}